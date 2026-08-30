<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { save } from '@tauri-apps/plugin-dialog';

  let { fileName = "", onStartOver } = $props<{ fileName: string; onStartOver: () => void }>();

  let isSavingVocals = $state(false);
  let isSavingInstrumental = $state(false);
  let playingTrack = $state<'vocals' | 'instrumental' | null>(null);

  async function handlePlay(type: 'vocals' | 'instrumental') {
    try {
      if (playingTrack) {
        await invoke("stop_preview");
      }
      if (playingTrack === type) {
        // Just toggled stop
        playingTrack = null;
        return;
      }
      playingTrack = type;
      await invoke("preview_audio", { trackType: type });
    } catch (e) {
      console.error(e);
      alert("Error playing preview: " + e);
      playingTrack = null;
    }
  }

  // Ensure playback stops when leaving this view
  import { onDestroy } from 'svelte';
  onDestroy(() => {
    invoke("stop_preview").catch(console.error);
  });

  async function handleSave(type: 'vocals' | 'instrumental') {
    try {
      if (type === 'vocals') isSavingVocals = true;
      else isSavingInstrumental = true;

      const originalName = fileName;
      const baseName = originalName.substring(0, originalName.lastIndexOf('.')) || originalName;
      
      const defaultPath = `${baseName}_${type}.wav`;

      const savePath = await save({
        filters: [{
          name: 'WAV Audio',
          extensions: ['wav']
        }],
        defaultPath: defaultPath
      });

      if (savePath) {
        await invoke("save_audio", { trackType: type, savePath: savePath });
        alert(`Successfully saved ${type} to:\n${savePath}`);
      }
    } catch (e) {
      console.error(e);
      alert("Error saving file: " + e);
    } finally {
      if (type === 'vocals') isSavingVocals = false;
      else isSavingInstrumental = false;
    }
  }
</script>

<div class="results-layout">
  <h2>Separation Complete</h2>
  <p class="subtitle">Your tracks are ready to save or preview.</p>
  
  <div class="cards">
    <!-- Instrumental Card -->
    <div class="track-card glass-panel">
      <div class="icon bg-cyan">
        <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 18V5l12-2v13"></path><circle cx="6" cy="18" r="3"></circle><circle cx="18" cy="16" r="3"></circle></svg>
      </div>
      <div class="info">
        <h3>Instrumental (Music)</h3>
        <p>Original track with center-channel removed.</p>
      </div>
      <div class="action-buttons">
        <button class="btn btn-icon" onclick={() => handlePlay('instrumental')} title="Preview">
          {#if playingTrack === 'instrumental'}
            <svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="6" y="4" width="4" height="16"></rect><rect x="14" y="4" width="4" height="16"></rect></svg>
          {:else}
            <svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="5 3 19 12 5 21 5 3"></polygon></svg>
          {/if}
        </button>
        <button class="btn btn-primary" onclick={() => handleSave('instrumental')} disabled={isSavingInstrumental}>
          {#if isSavingInstrumental} Saving... {:else} Save Music {/if}
        </button>
      </div>
    </div>

    <!-- Vocals Card -->
    <div class="track-card glass-panel">
      <div class="icon bg-purple">
        <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2c-1.7 0-3 1.2-3 2.6v6.8c0 1.4 1.3 2.6 3 2.6s3-1.2 3-2.6V4.6C15 3.2 13.7 2 12 2z"></path><path d="M19 10v1a7 7 0 0 1-14 0v-1"></path><line x1="12" y1="19" x2="12" y2="22"></line><line x1="8" y1="22" x2="16" y2="22"></line></svg>
      </div>
      <div class="info">
        <h3>Vocals (Acapella)</h3>
        <p>Mid-channel + Highpass EQ isolation.</p>
      </div>
      <div class="action-buttons">
        <button class="btn btn-icon" onclick={() => handlePlay('vocals')} title="Preview">
          {#if playingTrack === 'vocals'}
            <svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="6" y="4" width="4" height="16"></rect><rect x="14" y="4" width="4" height="16"></rect></svg>
          {:else}
            <svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="5 3 19 12 5 21 5 3"></polygon></svg>
          {/if}
        </button>
        <button class="btn btn-secondary" onclick={() => handleSave('vocals')} disabled={isSavingVocals}>
          {#if isSavingVocals} Saving... {:else} Save Vocals {/if}
        </button>
      </div>
    </div>
  </div>

  <button class="btn btn-outline" onclick={onStartOver}>
    Process Another File
  </button>
</div>

<style>
  .results-layout {
    width: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1.5rem;
  }

  .subtitle {
    margin-bottom: 2rem;
  }

  .cards {
    display: flex;
    gap: 2rem;
    width: 100%;
    justify-content: center;
    margin-bottom: 2rem;
  }

  .track-card {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    padding: 2.5rem 1.5rem;
    gap: 1.5rem;
    max-width: 350px;
  }

  .icon {
    width: 60px;
    height: 60px;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    color: #fff;
  }

  .bg-cyan { background: linear-gradient(135deg, #00e5ff, #007bb5); }
  .bg-purple { background: linear-gradient(135deg, #b026ff, #5b00b5); }

  .info h3 {
    margin: 0 0 0.5rem 0;
    font-size: 1.25rem;
  }

  .info p {
    margin: 0;
    font-size: 0.9rem;
    color: var(--text-secondary);
    line-height: 1.4;
  }

  .btn {
    padding: 0.75rem 2rem;
    border-radius: 8px;
    font-weight: 600;
    font-size: 1rem;
    cursor: pointer;
    border: none;
    transition: all 0.2s ease;
    width: 100%;
  }

  .btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .btn-primary {
    background: #00e5ff;
    color: #000;
  }
  .btn-primary:hover:not(:disabled) { background: #33eaff; transform: translateY(-2px); }

  .btn-secondary {
    background: #b026ff;
    color: #fff;
  }
  .btn-secondary:hover:not(:disabled) { background: #c252ff; transform: translateY(-2px); }

  .btn-outline {
    background: transparent;
    border: 1px solid rgba(255, 255, 255, 0.2);
    color: #fff;
    width: auto;
  }
  .btn-outline:hover { background: rgba(255, 255, 255, 0.05); }

  .action-buttons {
    display: flex;
    gap: 0.5rem;
    width: 100%;
  }

  .btn-icon {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 48px;
    height: 48px;
    padding: 0;
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.1);
    color: #fff;
    flex-shrink: 0;
  }
  
  .btn-icon:hover {
    background: rgba(255, 255, 255, 0.2);
    transform: translateY(-2px);
  }
</style>
