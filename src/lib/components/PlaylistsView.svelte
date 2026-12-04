<script lang="ts">
  import { open } from "@tauri-apps/plugin-dialog";
  import Icon from "./Icon.svelte";
  import { app } from "../state.svelte";
  import { assetUrl } from "../api";

  const IMAGE_FILTER = [
    { name: "Images", extensions: ["png", "jpg", "jpeg", "webp", "bmp", "gif"] }
  ];

  let draft = $state("");
  let draftCover = $state<string | null>(null);
  let renaming = $state<number | null>(null);
  let renameDraft = $state("");

  async function pickImage(): Promise<string | null> {
    const picked = await open({ multiple: false, filters: IMAGE_FILTER });
    return typeof picked === "string" ? picked : null;
  }

  async function create() {
    if (draft.trim().length === 0) {
      return;
    }
    await app.newPlaylist(draft, draftCover);
    draft = "";
    draftCover = null;
  }

  function openList(id: number) {
    void app.openPlaylist(id);
    app.view = "library";
  }

  function beginRename(id: number, name: string) {
    renaming = id;
    renameDraft = name;
  }

  async function finishRename(save: boolean) {
    const id = renaming;
    if (id === null) {
      return;
    }
    renaming = null;
    const name = renameDraft.trim();
    if (save && name.length > 0) {
      await app.renameList(id, name);
    }
  }

  function focusSelect(node: HTMLInputElement) {
    node.focus();
    node.select();
  }
</script>

{#snippet cover(path: string | null)}
  <span class="cover">
    {#if path}
      <img src={assetUrl(path)} alt="" draggable="false" />
    {:else}
      <Icon name="playlists" size={24} />
    {/if}
  </span>
{/snippet}

<section class="view">
  <header class="head">
    <div class="titles">
      <h2>Playlists</h2>
    </div>

    <form
      class="create"
      onsubmit={(event) => {
        event.preventDefault();
        void create();
      }}
    >
      <button
        type="button"
        class="pick"
        class:has={draftCover}
        onclick={async () => {
          draftCover = await pickImage();
        }}
        aria-label="Choose playlist image"
      >
        {#if draftCover}
          <img src={assetUrl(draftCover)} alt="" draggable="false" />
        {:else}
          <Icon name="plus" size={14} />
        {/if}
      </button>
      <input type="text" placeholder="New playlist name" bind:value={draft} spellcheck="false" />
      <button type="submit" disabled={draft.trim().length === 0} aria-label="Create playlist">
        <Icon name="check" size={15} />
      </button>
    </form>
  </header>

  {#if app.playlists.length === 0}
    <div class="empty">
      <span class="mark"><Icon name="playlists" size={26} /></span>
      <p class="lead">No playlists yet</p>
      <p class="sub">Name one above. Playlists reference tracks, they never copy files.</p>
    </div>
  {:else}
    <div class="grid">
      {#each app.playlists as playlist (playlist.id)}
        <article class="card">
          {#if renaming === playlist.id}
            <div class="face">
              {@render cover(playlist.coverPath)}
              <span class="meta">
                <input
                  class="rename"
                  bind:value={renameDraft}
                  use:focusSelect
                  onkeydown={(event) => {
                    if (event.key === "Enter") {
                      void finishRename(true);
                    } else if (event.key === "Escape") {
                      void finishRename(false);
                    }
                  }}
                  onblur={() => void finishRename(true)}
                  spellcheck="false"
                />
              </span>
            </div>
          {:else}
            <button class="face" onclick={() => openList(playlist.id)}>
              {@render cover(playlist.coverPath)}
              <span class="meta">
                <span class="name">{playlist.name}</span>
              </span>
            </button>
          {/if}

          <div class="tools">
            <button
              aria-label="Change image"
              onclick={async () => {
                const picked = await pickImage();
                if (picked) {
                  await app.setCover(playlist.id, picked);
                }
              }}
            >
              <Icon name="folder" size={14} />
            </button>
            <button aria-label="Rename" onclick={() => beginRename(playlist.id, playlist.name)}>
              <Icon name="edit" size={14} />
            </button>
            <button
              class="danger"
              aria-label="Delete playlist"
              onclick={() => void app.removePlaylist(playlist.id)}
            >
              <Icon name="trash" size={14} />
            </button>
          </div>
        </article>
      {/each}
    </div>
  {/if}
</section>

<style>
  .view {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
  }

  .head {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 16px;
    padding: 0 var(--gutter) 14px;
    flex-wrap: wrap;
  }

  .titles h2 {
    font-family: var(--font-display);
    font-size: 26px;
    font-weight: 640;
    letter-spacing: -0.02em;
    color: var(--text-primary);
    text-shadow: 0 2px 10px rgba(0, 0, 0, 0.55);
  }

  .create {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 36px;
    padding: 0 6px 0 13px;
    border-radius: var(--r-pill);
    background: rgba(0, 0, 0, 0.38);
    box-shadow: inset 0 0 0 1px var(--border);
  }

  .pick {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    flex: none;
    margin-left: -8px;
    border-radius: var(--r-xs);
    overflow: hidden;
    color: var(--text-muted);
    background: rgba(255, 255, 255, 0.08);
    box-shadow: inset 0 0 0 1px var(--border);
    transition:
      color var(--dur-fast) var(--ease-smooth),
      background var(--dur-fast) var(--ease-smooth);
  }

  .pick:hover {
    color: var(--text-primary);
    background: rgba(255, 255, 255, 0.18);
  }

  .pick img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .create input {
    width: 170px;
    background: none;
    border: none;
    outline: none;
    font: inherit;
    font-size: 13px;
    color: var(--text-primary);
    user-select: text;
  }

  .create input::placeholder {
    color: var(--text-muted);
  }

  .create button {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: var(--r-pill);
    color: var(--accent-contrast);
    background: var(--accent);
    transition:
      transform var(--dur-fast) var(--ease-out-back),
      opacity var(--dur-fast) var(--ease-smooth);
  }

  .create button:disabled {
    opacity: 0.35;
  }

  .create button:not(:disabled):hover {
    transform: scale(1.08);
  }

  .grid {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
    gap: 10px;
    padding: 0 var(--gutter) 12px;
    align-content: start;
  }

  .card {
    position: relative;
    border-radius: var(--r-md);
    background: rgba(0, 0, 0, 0.36);
    box-shadow: inset 0 0 0 1px var(--border);
    transition:
      background var(--dur-base) var(--ease-smooth),
      transform var(--dur-base) var(--ease-out-back);
  }

  .card:hover {
    background: rgba(0, 0, 0, 0.52);
    transform: translateY(-2px);
  }

  .face {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    padding: 12px;
    text-align: left;
  }

  .cover {
    display: grid;
    place-items: center;
    width: 50px;
    height: 50px;
    flex: none;
    border-radius: var(--r-sm);
    overflow: hidden;
    color: var(--text-secondary);
    background: rgba(255, 255, 255, 0.07);
    box-shadow: inset 0 0 0 1px var(--border);
  }

  .cover img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .meta {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .name {
    font-size: 13.5px;
    font-weight: 600;
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .rename {
    width: 100%;
    background: rgba(0, 0, 0, 0.5);
    border: none;
    outline: none;
    border-radius: var(--r-xs);
    padding: 2px 6px;
    font: inherit;
    font-size: 13px;
    color: var(--text-primary);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.28);
    user-select: text;
  }

  .tools {
    position: absolute;
    top: 8px;
    right: 8px;
    display: flex;
    gap: 4px;
    opacity: 0;
    transition: opacity var(--dur-fast) var(--ease-smooth);
  }

  .card:hover .tools {
    opacity: 1;
  }

  .tools button {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    border-radius: var(--r-xs);
    color: var(--text-muted);
    background: rgba(0, 0, 0, 0.5);
    transition:
      color var(--dur-fast) var(--ease-smooth),
      background var(--dur-fast) var(--ease-smooth);
  }

  .tools button:hover {
    color: var(--text-primary);
    background: rgba(255, 255, 255, 0.16);
  }

  .tools button.danger:hover {
    color: #fff;
    background: #b4262a;
  }

  .empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    text-align: center;
    padding: 30px;
  }

  .mark {
    display: grid;
    place-items: center;
    width: 62px;
    height: 62px;
    margin-bottom: 6px;
    border-radius: var(--r-lg);
    color: var(--text-secondary);
    background: rgba(0, 0, 0, 0.4);
    box-shadow: inset 0 0 0 1px var(--border);
  }

  .lead {
    font-family: var(--font-display);
    font-size: 16px;
    font-weight: 600;
    color: var(--text-primary);
    text-shadow: 0 2px 8px rgba(0, 0, 0, 0.6);
  }

  .sub {
    font-size: 12.5px;
    line-height: 1.6;
    max-width: 360px;
    color: var(--text-secondary);
    text-shadow: 0 1px 6px rgba(0, 0, 0, 0.65);
  }
</style>
