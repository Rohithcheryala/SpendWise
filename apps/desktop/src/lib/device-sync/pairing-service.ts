// apps/desktop/src/lib/device-sync/pairing-service.ts
//
// Real backend adapter for the device-pairing flow, wired to Tauri commands
// and events implemented in `src-tauri/src/lib.rs` (sw_device_sync backend).

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Readable, Writable } from "svelte/store";
import { get, writable } from "svelte/store";
import type { QrPayload } from "./qr";

export type PairingStatus =
  | "idle"
  | "starting"
  | "waiting"
  | "connected"
  | "failed"
  | "cancelled";

export interface PairingStateIdle {
  status: "idle";
}
export interface PairingStateStarting {
  status: "starting";
}
export interface PairingStateWaiting {
  status: "waiting";
  /** QR payload displayed while waiting for the phone to connect. */
  payload: QrPayload;
  startedAt: number;
}
export interface PairingStateConnected {
  status: "connected";
  /** Name of the connected phone. */
  phoneName: string;
  connectedAt: number;
}
export interface PairingStateFailed {
  status: "failed";
  /** Human-readable explanation of the failure. */
  error: string;
}
export interface PairingStateCancelled {
  status: "cancelled";
}

export type PairingState =
  | PairingStateIdle
  | PairingStateStarting
  | PairingStateWaiting
  | PairingStateConnected
  | PairingStateFailed
  | PairingStateCancelled;

export interface PairingService {
  readonly state: Readable<PairingState>;
  /** Start the pairing server and show the QR code. */
  start(): Promise<void>;
  /** Cancel the current pairing flow. */
  stop(): Promise<void>;
  /** Disconnect a connected phone. */
  disconnect(): Promise<void>;
}

const PAIRING_PORT = 7878;

export class RealPairingService implements PairingService {
  private _state: Writable<PairingState> = writable({ status: "idle" });
  readonly state: Readable<PairingState> = this._state;

  private unsubscribe: (() => void) | null = null;

  get current(): PairingState {
    return get(this._state);
  }

  private setState(partial: Partial<PairingState> & { status: PairingState["status"] }) {
    this._state.set({ ...this.current, ...partial });
  }

  async start(): Promise<void> {
    this.cancelListener();
    if (
      this.current.status !== "idle" &&
      this.current.status !== "failed" &&
      this.current.status !== "cancelled"
    ) {
      return;
    }

    this._state.set({ status: "starting" });

    try {
      // Start the WebSocket server on the desktop; returns ws://<ip>:<port>.
      const serverUrl: string = await invoke("start_pairing_server", {
        port: PAIRING_PORT,
      });

      const url = new URL(serverUrl);
      const payload: QrPayload = {
        device_name: "Desktop",
        ip: url.hostname,
        port: parseInt(url.port, 10),
        protocol: "ws",
      };

      this._state.set({
        status: "waiting",
        payload,
        startedAt: Date.now(),
      });

      // Listen for the phone-connected event emitted by the Rust backend.
      this.unsubscribe = await listen("device-sync:connected", () => {
        if (this.current.status === "waiting" || this.current.status === "starting") {
          this._state.set({
            status: "connected",
            phoneName: "Android Phone",
            connectedAt: Date.now(),
          });
        }
      });

      // Listen for server errors.
      await listen("device-sync:error", (event) => {
        const error = (event.payload as { error?: string })?.error;
        if (this.current.status === "waiting" || this.current.status === "starting") {
          this._state.set({
            status: "failed",
            error: error ?? "Pairing server failed to start",
          });
        }
      });
    } catch (err) {
      this._state.set({
        status: "failed",
        error: err instanceof Error ? err.message : String(err),
      });
    }
  }

  async stop(): Promise<void> {
    this.cancelListener();
    const state = this.current;
    if (state.status === "idle") {
      return;
    }
    if (state.status === "connected") {
      await this.disconnect();
      return;
    }

    try {
      await invoke("stop_pairing_server");
    } catch {
      // ignore errors while stopping
    }

    this._state.set({ status: "cancelled" });
  }

  async disconnect(): Promise<void> {
    this.cancelListener();
    if (this.current.status !== "connected") {
      return;
    }

    try {
      await invoke("stop_pairing_server");
    } catch {
      // ignore
    }

    this._state.set({ status: "idle" });
  }

  private cancelListener(): void {
    if (this.unsubscribe) {
      this.unsubscribe();
      this.unsubscribe = null;
    }
  }
}

export const pairingService = new RealPairingService();
