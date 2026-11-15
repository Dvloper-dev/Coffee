export const BASS_MIN = 0.1;
export const BASS_MAX = 10;
export const SPEED_MIN = 0.5;
export const SPEED_MAX = 2;

export const EQ_BANDS = [60, 230, 910, 3600, 14000];

const SMOOTH = 0.04;

function toDecibels(multiplier: number): number {
  const safe = Math.min(BASS_MAX, Math.max(BASS_MIN, multiplier));
  return 20 * Math.log10(safe);
}

function buildImpulse(ctx: AudioContext, seconds: number, decay: number): AudioBuffer {
  const rate = ctx.sampleRate;
  const length = Math.max(1, Math.floor(rate * seconds));
  const impulse = ctx.createBuffer(2, length, rate);

  for (let channel = 0; channel < 2; channel += 1) {
    const data = impulse.getChannelData(channel);
    for (let i = 0; i < length; i += 1) {
      const envelope = Math.pow(1 - i / length, decay);
      data[i] = (Math.random() * 2 - 1) * envelope;
    }
  }

  return impulse;
}

export class AudioEngine {
  readonly element: HTMLAudioElement;

  private ctx: AudioContext | null = null;
  private source: MediaElementAudioSourceNode | null = null;
  private preamp: GainNode | null = null;
  private bass: BiquadFilterNode | null = null;
  private bands: BiquadFilterNode[] = [];
  private dry: GainNode | null = null;
  private wet: GainNode | null = null;
  private convolver: ConvolverNode | null = null;
  private limiter: DynamicsCompressorNode | null = null;
  private bypass: GainNode | null = null;
  private master: GainNode | null = null;
  private analyserNode: AnalyserNode | null = null;
  private reverbSize = 0.5;
  private limiterOn = true;

  constructor() {
    this.element = new Audio();
    this.element.preload = "auto";
    this.element.crossOrigin = "anonymous";
  }

  get analyser(): AnalyserNode | null {
    return this.analyserNode;
  }

  get context(): AudioContext | null {
    return this.ctx;
  }

  ensure(): void {
    if (this.ctx) {
      return;
    }

    const ctx = new AudioContext();
    this.ctx = ctx;

    this.source = ctx.createMediaElementSource(this.element);

    this.preamp = ctx.createGain();
    this.preamp.gain.value = 1;

    this.bass = ctx.createBiquadFilter();
    this.bass.type = "lowshelf";
    this.bass.frequency.value = 110;
    this.bass.gain.value = 0;

    this.bands = EQ_BANDS.map((frequency) => {
      const filter = ctx.createBiquadFilter();
      filter.type = "peaking";
      filter.frequency.value = frequency;
      filter.Q.value = 1.1;
      filter.gain.value = 0;
      return filter;
    });

    this.convolver = ctx.createConvolver();
    this.convolver.buffer = buildImpulse(ctx, 2.4, 2.6);

    this.dry = ctx.createGain();
    this.dry.gain.value = 1;

    this.wet = ctx.createGain();
    this.wet.gain.value = 0;

    this.limiter = ctx.createDynamicsCompressor();
    this.limiter.threshold.value = -2;
    this.limiter.knee.value = 0;
    this.limiter.ratio.value = 20;
    this.limiter.attack.value = 0.003;
    this.limiter.release.value = 0.12;

    this.bypass = ctx.createGain();
    this.bypass.gain.value = 0;

    this.master = ctx.createGain();
    this.master.gain.value = 0.7;

    this.analyserNode = ctx.createAnalyser();
    this.analyserNode.fftSize = 2048;
    this.analyserNode.smoothingTimeConstant = 0.82;

    let node: AudioNode = this.source;
    node.connect(this.preamp);
    node = this.preamp;
    node.connect(this.bass);
    node = this.bass;

    for (const band of this.bands) {
      node.connect(band);
      node = band;
    }

    node.connect(this.dry);
    node.connect(this.convolver);
    this.convolver.connect(this.wet);

    this.dry.connect(this.limiter);
    this.wet.connect(this.limiter);
    this.dry.connect(this.bypass);
    this.wet.connect(this.bypass);

    this.limiter.connect(this.master);
    this.bypass.connect(this.master);
    this.master.connect(this.analyserNode);
    this.analyserNode.connect(ctx.destination);

    this.applyLimiter(this.limiterOn);
  }

  async resume(): Promise<void> {
    this.ensure();
    if (this.ctx && this.ctx.state === "suspended") {
      await this.ctx.resume();
    }
  }

  private ramp(param: AudioParam | undefined, value: number): void {
    if (!param || !this.ctx) {
      return;
    }
    const now = this.ctx.currentTime;
    param.cancelScheduledValues(now);
    param.setTargetAtTime(value, now, SMOOTH);
  }

  setBass(multiplier: number): void {
    this.ensure();
    this.ramp(this.bass?.gain, toDecibels(multiplier));
  }

  setPreamp(value: number): void {
    this.ensure();
    this.ramp(this.preamp?.gain, Math.max(0, value));
  }

  setVolume(value: number): void {
    this.ensure();
    this.ramp(this.master?.gain, Math.min(1, Math.max(0, value)));
  }

  setEq(values: number[]): void {
    this.ensure();
    this.bands.forEach((band, index) => {
      this.ramp(band.gain, values[index] ?? 0);
    });
  }

  setReverb(amount: number): void {
    this.ensure();
    const mix = Math.min(1, Math.max(0, amount));
    this.ramp(this.wet?.gain, mix);
    this.ramp(this.dry?.gain, 1 - mix * 0.45);
  }

  setReverbSize(size: number): void {
    this.ensure();
    const clamped = Math.min(1, Math.max(0, size));
    if (Math.abs(clamped - this.reverbSize) < 0.02 || !this.ctx || !this.convolver) {
      return;
    }
    this.reverbSize = clamped;
    const seconds = 0.6 + clamped * 4.4;
    const decay = 1.6 + clamped * 2.6;
    this.convolver.buffer = buildImpulse(this.ctx, seconds, decay);
  }

  applyLimiter(enabled: boolean): void {
    this.ensure();
    this.limiterOn = enabled;
    this.ramp(this.limiter?.threshold, enabled ? -2 : 0);
    this.ramp(this.bypass?.gain, enabled ? 0 : 1);
    this.ramp(this.dry?.gain, this.dry?.gain.value ?? 1);
    if (this.limiter) {
      this.limiter.ratio.value = enabled ? 20 : 1;
    }
  }

  setSpeed(rate: number, preservePitch: boolean): void {
    const clamped = Math.min(SPEED_MAX, Math.max(SPEED_MIN, rate));
    this.element.preservesPitch = preservePitch;
    this.element.playbackRate = clamped;
  }

  async load(src: string): Promise<void> {
    this.ensure();
    this.element.src = src;
    this.element.load();
  }

  async play(): Promise<void> {
    await this.resume();
    await this.element.play();
  }

  pause(): void {
    this.element.pause();
  }

  seek(seconds: number): void {
    if (Number.isFinite(seconds)) {
      this.element.currentTime = Math.max(0, seconds);
    }
  }

  levels(target: Uint8Array<ArrayBuffer>): void {
    if (this.analyserNode) {
      this.analyserNode.getByteFrequencyData(target);
    }
  }
}

export const engine = new AudioEngine();
