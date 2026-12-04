export const BASS_MIN = 0.1;
export const BASS_MAX = 10;
export const SPEED_MIN = 0.5;
export const SPEED_MAX = 2;

export const EQ_BANDS = [60, 230, 910, 3600, 14000];

const SMOOTH = 0.04;
const BASS_FREQUENCY = 110;

function toDecibels(multiplier: number): number {
  return 20 * Math.log10(Math.min(BASS_MAX, Math.max(BASS_MIN, multiplier)));
}

function buildImpulse(context: AudioContext, size: number): AudioBuffer {
  const seconds = 0.6 + size * 4.4;
  const decay = 1.6 + size * 2.6;
  const length = Math.max(1, Math.floor(context.sampleRate * seconds));
  const impulse = context.createBuffer(2, length, context.sampleRate);

  for (let channel = 0; channel < 2; channel += 1) {
    const data = impulse.getChannelData(channel);
    for (let i = 0; i < length; i += 1) {
      data[i] = (Math.random() * 2 - 1) * Math.pow(1 - i / length, decay);
    }
  }

  return impulse;
}

export class AudioEngine {
  readonly element: HTMLAudioElement;

  private context: AudioContext | null = null;
  private preamp: GainNode | null = null;
  private bass: BiquadFilterNode | null = null;
  private bands: BiquadFilterNode[] = [];
  private dry: GainNode | null = null;
  private wet: GainNode | null = null;
  private convolver: ConvolverNode | null = null;
  private limiter: DynamicsCompressorNode | null = null;
  private master: GainNode | null = null;
  private reverbSize = 0.5;

  constructor() {
    this.element = new Audio();
    this.element.preload = "auto";
    this.element.crossOrigin = "anonymous";
  }

  ensure(): void {
    if (this.context) {
      return;
    }

    const context = new AudioContext();
    this.context = context;

    const source = context.createMediaElementSource(this.element);

    this.preamp = context.createGain();

    this.bass = context.createBiquadFilter();
    this.bass.type = "lowshelf";
    this.bass.frequency.value = BASS_FREQUENCY;
    this.bass.gain.value = 0;

    this.bands = EQ_BANDS.map((frequency) => {
      const filter = context.createBiquadFilter();
      filter.type = "peaking";
      filter.frequency.value = frequency;
      filter.Q.value = 1.1;
      filter.gain.value = 0;
      return filter;
    });

    this.convolver = context.createConvolver();
    this.convolver.buffer = buildImpulse(context, this.reverbSize);

    this.dry = context.createGain();
    this.dry.gain.value = 1;

    this.wet = context.createGain();
    this.wet.gain.value = 0;

    this.limiter = context.createDynamicsCompressor();
    this.limiter.threshold.value = -2;
    this.limiter.knee.value = 0;
    this.limiter.ratio.value = 20;
    this.limiter.attack.value = 0.003;
    this.limiter.release.value = 0.12;

    this.master = context.createGain();
    this.master.gain.value = 0.7;

    let node: AudioNode = source;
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
    this.limiter.connect(this.master);
    this.master.connect(context.destination);
  }

  async resume(): Promise<void> {
    this.ensure();
    if (this.context && this.context.state === "suspended") {
      await this.context.resume();
    }
  }

  private ramp(param: AudioParam | undefined, value: number): void {
    if (!param || !this.context) {
      return;
    }
    const now = this.context.currentTime;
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
    if (Math.abs(clamped - this.reverbSize) < 0.02 || !this.context || !this.convolver) {
      return;
    }
    this.reverbSize = clamped;
    this.convolver.buffer = buildImpulse(this.context, clamped);
  }

  applyLimiter(enabled: boolean): void {
    this.ensure();
    if (!this.limiter) {
      return;
    }
    this.limiter.ratio.value = enabled ? 20 : 1;
    this.ramp(this.limiter.threshold, enabled ? -2 : 0);
  }

  setSpeed(rate: number, preservePitch: boolean): void {
    const clamped = Math.min(SPEED_MAX, Math.max(SPEED_MIN, rate));
    this.element.preservesPitch = preservePitch;
    this.element.defaultPlaybackRate = clamped;
    this.element.playbackRate = clamped;
  }

  load(src: string): void {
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

  stop(): void {
    this.element.pause();
    this.element.removeAttribute("src");
    this.element.load();
  }

  seek(seconds: number): void {
    if (Number.isFinite(seconds)) {
      this.element.currentTime = Math.max(0, seconds);
    }
  }
}

export const engine = new AudioEngine();
