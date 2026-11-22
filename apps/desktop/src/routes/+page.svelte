<script lang="ts">
  import { pairingService } from "$lib/device-sync/pairing-service";
  import { generateQrSvg } from "$lib/device-sync/qr";

  // Reactive view of the pairing store. This is where real Tauri events will
  // drive the UI later; today the store is advanced by the mock service.
  const pairingStore = pairingService.state;

  let pairingState = $derived($pairingStore);

  let qrSvg = $state("");
  let connectedFor = $state(0);

  // (Re)generate the QR code whenever the flow enters the waiting state.
  $effect(() => {
    const current = $pairingStore;
    if (current.status !== "waiting") {
      qrSvg = "";
      return;
    }
    qrSvg = "";
    generateQrSvg(current.payload, { size: 280 }).then((svg) => {
      // Only apply the result if we are still waiting; the user may have
      // cancelled or the phone may have connected in the meantime.
      if ($pairingStore.status === "waiting") {
        qrSvg = svg;
      }
    });
  });

  // Tick the connection duration while a phone is paired.
  $effect(() => {
    const current = $pairingStore;
    let interval: ReturnType<typeof setInterval> | null = null;
    if (current.status === "connected") {
      interval = setInterval(() => {
        connectedFor = Math.floor((Date.now() - current.connectedAt) / 1000);
      }, 1000);
      connectedFor = Math.floor((Date.now() - current.connectedAt) / 1000);
    }
    return () => {
      if (interval) clearInterval(interval);
    };
  });

  function formatDuration(seconds: number): string {
    const m = Math.floor(seconds / 60);
    const s = seconds % 60;
    if (m > 0) return `${m}m ${s}s`;
    return `${s}s`;
  }

  let statusText = $derived.by(() => {
    switch ($pairingStore.status) {
      case "idle":
        return "Not paired";
      case "starting":
        return "Starting pairing server";
      case "waiting":
        return "Waiting for your phone to connect";
      case "connected":
        return "Phone connected";
      case "failed":
        return "Pairing failed";
      case "cancelled":
        return "Pairing cancelled";
    }
  });

  let dotColor = $derived.by(() => {
    switch ($pairingStore.status) {
      case "connected":
        return "var(--sw-success)";
      case "failed":
        return "var(--sw-error)";
      case "starting":
      case "waiting":
        return "var(--sw-primary)";
      default:
        return "var(--sw-text-muted)";
    }
  });

  async function handleStart() {
    await pairingService.start();
  }

  async function handleCancel() {
    await pairingService.stop();
  }

  async function handleRetry() {
    await pairingService.start();
  }

  async function handleDisconnect() {
    await pairingService.disconnect();
  }
</script>

<div class="screen">
  <div class="wrapper">
    <div class="status-bar">
      <span
        class="status-dot"
        aria-hidden="true"
        style:background-color={dotColor}
      ></span>
      <span class="status-text">{statusText}</span>
    </div>

    {#if pairingState.status === "idle"}
      <section class="panel idle">
        <div class="mark" aria-hidden="true">
          <svg
            width="44"
            height="44"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.4"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <path d="M12 2L2 7l10 5 10-5-10-5z" />
            <path d="M2 17l10 5 10-5" />
            <path d="M2 12l10 5 10-5" />
          </svg>
        </div>
        <h1 class="title">Connect your phone</h1>
        <p class="lead">
          Link Spendwise on your phone to this desktop so you can browse and
          manage your spending on a bigger screen.
        </p>
        <p class="hint">
          Make sure your phone and this computer are on the same Wi-Fi network
          before you start.
        </p>
        <div class="actions">
          <button class="button button--primary" onclick={handleStart}>
            Start pairing
          </button>
        </div>
      </section>
    {:else if pairingState.status === "starting"}
      <section class="panel starting">
        <div class="spinner" aria-hidden="true"></div>
        <h1 class="title">Starting pairing server</h1>
        <p class="lead">Getting the WebSocket server ready…</p>
        <div class="actions">
          <button class="button" onclick={handleCancel}>
            Cancel pairing
          </button>
        </div>
      </section>
    {:else if pairingState.status === "waiting"}
      <section class="panel waiting">
        <div class="qr-wrap">{@html qrSvg}</div>
        <p class="caption">
          Scan this code with the Spendwise app on your phone
        </p>
        <div class="device">
          <span class="device-name">Desktop</span>
          <p class="device-value">{pairingState.payload.device_name}</p>
        </div>
        <p class="endpoint">
          <code>{pairingState.payload.ip}:{pairingState.payload.port}</code>
        </p>
        <p class="status-note">Waiting for your phone to connect</p>
        <div class="actions">
          <button class="button button--cancel" onclick={handleCancel}>
            Cancel pairing
          </button>
        </div>
      </section>
    {:else if pairingState.status === "connected"}
      <section class="panel connected">
        <span class="badge">Connected</span>
        <h1 class="title">Phone linked</h1>
        <p class="lead">Your phone is connected and synced.</p>
        <div class="device">
          <span class="device-name">Phone</span>
          <p class="device-value">{pairingState.phoneName}</p>
        </div>
        <p class="connected-time">
          Connected <strong>{formatDuration(connectedFor)}</strong>
        </p>
        <div class="actions">
          <button class="button button--cancel" onclick={handleDisconnect}>
            Disconnect phone
          </button>
        </div>
      </section>
    {:else if pairingState.status === "failed"}
      <section class="panel failed">
        <div class="mark" aria-hidden="true">
          <svg
            width="44"
            height="44"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.4"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <circle cx="12" cy="12" r="10" />
            <path d="M12 8v4" />
            <path d="M12 16h.01" />
          </svg>
        </div>
        <h1 class="title">Pairing failed</h1>
        <p class="lead">{pairingState.error}</p>
        <div class="actions">
          <button class="button button--primary" onclick={handleRetry}>
            Try again
          </button>
        </div>
      </section>
    {:else if pairingState.status === "cancelled"}
      <section class="panel cancelled">
        <div class="mark" aria-hidden="true">
          <svg
            width="44"
            height="44"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.4"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <path d="M18 6L6 18" />
            <path d="M6 6l12 12" />
          </svg>
        </div>
        <h1 class="title">Pairing cancelled</h1>
        <p class="lead">You can start pairing again whenever you are ready.</p>
        <div class="actions">
          <button class="button button--primary" onclick={handleStart}>
            Start pairing
          </button>
        </div>
      </section>
    {/if}
  </div>
</div>

<style>
  :root {
    --sw-bg: #ffffff;
    --sw-text: #1c1e24;
    --sw-text-muted: #6b6f7c;
    --sw-border: #dcdde2;
    --sw-primary: #0175c2;
    --sw-success: #15803d;
    --sw-error: #b91c1c;
    --sw-radius: 8px;
  }

  *,
  *::before,
  *::after {
    box-sizing: border-box;
  }

  :global(body) {
    margin: 0;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--sw-bg);
    color: var(--sw-text);
    font-family:
      Inter,
      ui-sans-serif,
      system-ui,
      -apple-system,
      BlinkMacSystemFont,
      "Segoe UI",
      Roboto,
      sans-serif;
    font-size: 15px;
    line-height: 1.5;
    -webkit-font-smoothing: antialiased;
  }

  .screen {
    width: 100%;
    max-width: 460px;
    padding: 32px 24px;
  }

  .wrapper {
    display: flex;
    flex-direction: column;
    align-items: center;
  }

  .status-bar {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 0 0 32px;
    padding: 0 0 16px;
    border-bottom: 1px solid var(--sw-border);
    width: 100%;
  }

  .status-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--sw-text-muted);
  }

  .status-text {
    font-size: 13px;
    font-weight: 500;
    letter-spacing: 0.4px;
    text-transform: uppercase;
    color: var(--sw-text-muted);
  }

  .panel {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
  }

  .mark {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 44px;
    height: 44px;
    margin: 0 0 20px;
    color: var(--sw-text-muted);
  }

  .title {
    margin: 0 0 10px;
    font-size: 24px;
    font-weight: 600;
    letter-spacing: -0.5px;
    color: var(--sw-text);
  }

  .lead {
    margin: 0 0 14px;
    font-size: 16px;
    color: var(--sw-text-muted);
  }

  .hint {
    margin: 0 0 26px;
    font-size: 14px;
    color: var(--sw-text-muted);
  }

  .actions {
    display: flex;
    gap: 10px;
    margin-top: 24px;
    width: 100%;
  }

  .button {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    height: 44px;
    padding: 0 22px;
    border: 1px solid var(--sw-border);
    border-radius: var(--sw-radius);
    background: #ffffff;
    color: var(--sw-text);
    font-size: 15px;
    font-weight: 500;
    cursor: pointer;
    transition:
      border-color 0.15s,
      background 0.15s;
  }

  .button:hover {
    border-color: #bdc1c9;
  }

  .button:active {
    background: #f4f5f7;
  }

  .button--primary {
    border-color: var(--sw-primary);
    background: var(--sw-primary);
    color: #ffffff;
  }

  .button--primary:hover {
    background: #0267a3;
    border-color: #0267a3;
  }

  .button--cancel {
    color: var(--sw-error);
  }

  .button--cancel:hover {
    background: rgba(185, 28, 28, 0.06);
    border-color: rgba(185, 28, 28, 0.2);
  }

  .spinner {
    width: 40px;
    height: 40px;
    margin: 0 0 18px;
    border: 2.5px solid var(--sw-border);
    border-top-color: var(--sw-primary);
    border-radius: 50%;
    animation: sw-spin 0.7s linear infinite;
  }

  @keyframes sw-spin {
    to {
      transform: rotate(360deg);
    }
  }

  /* ---------------------------------------------------------------- waiting */
  .qr-wrap {
    margin: 0 0 16px;
  }

  :global(.qr-wrap svg) {
    display: block;
    margin: 0 auto;
    background: #ffffff;
    shape-rendering: crispEdges;
    box-shadow: 0 4px 16px rgba(0, 0, 0, 0.08);
  }

  .caption {
    margin: 0 0 20px;
    font-size: 14px;
    color: var(--sw-text-muted);
  }

  .device {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 12px;
    margin: 0 0 6px;
  }

  .device-name {
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.6px;
    text-transform: uppercase;
    color: var(--sw-text-muted);
  }

  .device-value {
    margin: 0;
    font-size: 20px;
    font-weight: 600;
    letter-spacing: -0.4px;
    color: var(--sw-text);
  }

  .endpoint {
    margin: 0 0 20px;
  }

  .endpoint code {
    font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas,
      monospace;
    font-size: 13px;
    padding: 2px 8px;
    border-radius: 6px;
    background: #f4f5f7;
    border: 1px solid var(--sw-border);
    color: var(--sw-text-muted);
  }

  .status-note {
    margin: 0 0 26px;
    font-size: 16px;
    font-weight: 500;
    color: var(--sw-text);
  } /* -------------------------------------------------------------- connected */
  .badge {
    margin: 0 0 16px;
    padding: 4px 12px;
    border-radius: 20px;
    background: #e6f4ee;
    color: var(--sw-success);
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.6px;
    text-transform: uppercase;
  }

  .connected-time {
    margin: 10px 0 26px;
    font-size: 15px;
    color: var(--sw-text-muted);
  }

  .connected-time strong {
    color: var(--sw-text);
  }

  /* ---------------------------------------------------------------- failed */
  .failed .mark {
    margin-bottom: 20px;
    color: var(--sw-error);
  }

  /* -------------------------------------------------------------- cancelled */
  .cancelled .mark {
    color: var(--sw-text-muted);
  }

  @media (prefers-color-scheme: dark) {
    :root {
      --sw-bg: #23242a;
      --sw-text: #e8e9ed;
      --sw-text-muted: #9aa0ab;
      --sw-border: #3a3b42;
    }

    .button {
      background: #2e2f36;
      border-color: var(--sw-border);
      color: var(--sw-text);
    }

    .button:hover {
      border-color: #505159;
      background: #3a3b42;
    }

    .button:active {
      background: #45464d;
    }

    .button--primary {
      background: var(--sw-primary);
    }

    .endpoint code {
      background: #2e2f36;
      border-color: var(--sw-border);
      color: var(--sw-text-muted);
    }

    .badge {
      background: #1f352c;
      color: #6fceae;
    }

    :global(.qr-wrap svg) {
      background: #2e2f36;
    }

    .button--cancel:hover {
      background: rgba(185, 28, 28, 0.12);
    }
  }
</style>
