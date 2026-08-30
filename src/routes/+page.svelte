<script lang="ts">
  import AudioUploader from "$lib/components/AudioUploader.svelte";
  import ProcessingWizard from "$lib/components/ProcessingWizard.svelte";
  import ResultsView from "$lib/components/ResultsView.svelte";

  let wizardState = $state<"UPLOAD" | "PROCESSING" | "RESULTS">("UPLOAD");
  let currentFilePath = $state<string>("");
  let currentFileName = $state<string>("");

  function handleAudioLoaded(filePath: string) {
    currentFilePath = filePath;
    currentFileName = filePath.split('\\').pop()?.split('/').pop() || "Audio File";
    wizardState = "PROCESSING";
  }
  
  function handleProcessingComplete() {
    wizardState = "RESULTS";
  }
  
  function handleStartOver() {
    currentFilePath = "";
    currentFileName = "";
    wizardState = "UPLOAD";
  }
</script>

<div class="workspace">
  <!-- Top Header Bar -->
  <header class="header glass-panel">
    <div class="logo">
      <div class="logo-icon">
        <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2v20"></path><path d="M17 5v14"></path><path d="M22 10v4"></path><path d="M7 5v14"></path><path d="M2 10v4"></path></svg>
      </div>
      <h1>Universal Audio Separator</h1>
    </div>
    {#if currentFileName}
      <div class="file-badge">
        <svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 18V5l12-2v13"></path><circle cx="6" cy="18" r="3"></circle><circle cx="18" cy="16" r="3"></circle></svg>
        {currentFileName}
      </div>
    {/if}
  </header>

  <main class="main-content">
    {#if wizardState === "UPLOAD"}
      <div class="center-container">
        <h2>Upload Audio</h2>
        <p>Select a file to separate instruments and vocals using traditional DSP.</p>
        <AudioUploader onAudioLoaded={handleAudioLoaded} />
      </div>
    {:else if wizardState === "PROCESSING"}
      <div class="center-container">
        <ProcessingWizard filePath={currentFilePath} fileName={currentFileName} onComplete={handleProcessingComplete} />
      </div>
    {:else if wizardState === "RESULTS"}
      <div class="center-container results-container">
        <ResultsView fileName={currentFileName} onStartOver={handleStartOver} />
      </div>
    {/if}
  </main>
</div>

<style>
  .workspace {
    display: flex;
    flex-direction: column;
    height: 100vh;
    width: 100vw;
    overflow: hidden;
  }

  .header {
    height: 60px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 2rem;
    margin: 1rem;
    border-radius: 12px;
  }

  .logo {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  .logo-icon {
    color: #00e5ff;
  }

  h1 {
    font-size: 1.25rem;
    font-weight: 500;
    margin: 0;
    letter-spacing: -0.5px;
    background: linear-gradient(90deg, #fff, #a5f3fc);
    -webkit-background-clip: text;
    background-clip: text;
    -webkit-text-fill-color: transparent;
  }

  .file-badge {
    background: rgba(0, 229, 255, 0.1);
    border: 1px solid rgba(0, 229, 255, 0.3);
    padding: 0.4rem 1rem;
    border-radius: 20px;
    font-size: 0.85rem;
    color: #00e5ff;
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .main-content {
    flex: 1;
    display: flex;
    justify-content: center;
    align-items: center;
    padding: 1rem;
    overflow-y: auto;
  }
  
  .center-container {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    width: 100%;
    max-width: 800px;
    text-align: center;
    gap: 2rem;
  }

  .results-container {
    max-width: 1000px;
    align-items: stretch;
  }
  
  h2 {
    font-size: 2rem;
    font-weight: 600;
    margin: 0;
  }
  
  p {
    color: var(--text-secondary);
    font-size: 1.1rem;
    margin: 0;
    max-width: 500px;
  }
</style>
