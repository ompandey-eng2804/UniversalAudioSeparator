<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';

  let { filePath = "", fileName = "", onComplete } = $props<{ filePath: string; fileName: string; onComplete: () => void }>();

  let progress = $state(0);
  let statusText = $state("Analyzing Audio...");

  onMount(async () => {
    const interval = setInterval(() => {
      // Asymptote at 95% while waiting for the heavy Rust AI task to finish
      if (progress < 95) {
        progress += (95 - progress) * 0.02;
      }
      
      if (progress > 30 && progress <= 50) statusText = "Applying AI Separation...";
      if (progress > 50 && progress <= 80) statusText = "Isolating Vocals & Instrumentals...";
      if (progress > 80) statusText = "Processing... (This takes a few minutes on CPU!)";
    }, 500);

    try {
      // Call Rust backend to actually do the DSP phase cancellation and generate temp files
      await invoke("process_separation", { path: filePath });
      
      clearInterval(interval);
      progress = 100;
      statusText = "Separation Complete!";
      
      setTimeout(() => {
        onComplete();
      }, 800);
      
    } catch (e) {
      clearInterval(interval);
      console.error(e);
      statusText = "Error during processing: " + e;
    }
  });
</script>

<div class="wizard-container glass-panel">
  <div class="spinner-container">
    <svg class="spinner" viewBox="0 0 50 50">
      <circle class="path" cx="25" cy="25" r="20" fill="none" stroke-width="5"></circle>
    </svg>
    <div class="percentage">{Math.round(progress)}%</div>
  </div>
  
  <h3>{statusText}</h3>
  <p>Processing: {fileName}</p>
</div>

<style>
  .wizard-container {
    padding: 4rem;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2rem;
    width: 100%;
  }

  h3 {
    font-size: 1.5rem;
    font-weight: 500;
    margin: 0;
    color: #fff;
  }

  p {
    color: var(--text-secondary);
    font-size: 0.9rem;
    margin: 0;
    max-width: 80%;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .spinner-container {
    position: relative;
    width: 120px;
    height: 120px;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .percentage {
    position: absolute;
    font-size: 1.25rem;
    font-weight: 600;
    color: #00e5ff;
  }

  .spinner {
    animation: rotate 2s linear infinite;
    width: 100%;
    height: 100%;
  }

  .path {
    stroke: #00e5ff;
    stroke-linecap: round;
    animation: dash 1.5s ease-in-out infinite;
  }

  @keyframes rotate {
    100% { transform: rotate(360deg); }
  }

  @keyframes dash {
    0% { stroke-dasharray: 1, 150; stroke-dashoffset: 0; }
    50% { stroke-dasharray: 90, 150; stroke-dashoffset: -35; }
    100% { stroke-dasharray: 90, 150; stroke-dashoffset: -124; }
  }
</style>
