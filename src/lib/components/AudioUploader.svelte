<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { open } from "@tauri-apps/plugin-dialog";

  let isDragging = $state(false);
  
  // Custom event to pass absolute path back to parent
  let { onAudioLoaded } = $props<{ onAudioLoaded: (filePath: string) => void }>();

  async function handleFile(filePath: string) {
    // Immediately pass the absolute path. We skip decoding here to make upload instant!
    onAudioLoaded(filePath);
  }

  function onDragOver(e: DragEvent) {
    e.preventDefault();
    isDragging = true;
  }

  function onDragLeave() {
    isDragging = false;
  }

  async function onDrop(e: DragEvent) {
    e.preventDefault();
    isDragging = false;
    alert("Drag & drop directly from OS requires fs drop setup. For now, please use Browse Files.");
  }

  async function openFilePicker() {
    try {
      const selected = await open({
        multiple: false,
        filters: [{
          name: 'Audio Files',
          extensions: ['mp3', 'wav', 'flac', 'ogg', 'm4a']
        }]
      });
      
      if (selected && typeof selected === 'string') {
        await handleFile(selected);
      }
    } catch (e) {
      console.error("File picker error:", e);
    }
  }
</script>

<div 
  class="uploader glass-panel {isDragging ? 'dragging' : ''}"
  ondragover={onDragOver}
  ondragleave={onDragLeave}
  ondrop={onDrop}
>
  <div class="content">
    <svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
      <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path>
      <polyline points="17 8 12 3 7 8"></polyline>
      <line x1="12" y1="3" x2="12" y2="15"></line>
    </svg>
    <h3>Drag and Drop Audio</h3>
    <p>or</p>
    <button class="btn btn-primary" onclick={openFilePicker}>Browse Files</button>
  </div>
</div>

<style>
  .uploader {
    padding: 40px;
    text-align: center;
    transition: all 0.3s ease;
    border: 2px dashed rgba(255, 255, 255, 0.2);
  }

  .uploader.dragging {
    background: rgba(0, 229, 255, 0.05);
    border-color: var(--accent);
    transform: scale(1.02);
  }

  .content {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 16px;
  }

  svg {
    color: var(--accent);
    margin-bottom: 8px;
  }

  h3 {
    font-size: 1.5rem;
    font-weight: 600;
  }

  p {
    color: var(--text-muted);
  }
</style>
