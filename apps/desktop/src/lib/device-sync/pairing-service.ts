// apps/desktop/src/lib/device-sync/pairing-service.ts

// Mock backend for the device-pairing flow.
//
// This is a temporary stand-in for the Rust WebSocket backend. All real
// backend operations — start/stop server, QR connection details, and the
// phone-connected / phone-disconnected events — are simulated here behind a
// small interface so the UI can be built and reviewed without the native
// layer. When the Tauri commands and events exist, this service is replaced
// by a thin adapter; the UI layer does not change.

import type { Readable, Writable } from "svelte/store";
import { get, writable } from "svelte/store";
import { mockConnectionDetails, type QrPayload } from "./qr";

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
  /** Name of the connected phone (mock value until the backend provides it). */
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

// Mock timing. Replaced by real backend events later.
const MOCK_SERVER_START_MS = 1200;
const MOCK_PHONE_CONNECT_MS = 4000;
// Share of mock connection attempts that fail, so the failure path can be reviewed.
const MOCK_FAILURE_CHANCE = 0.15;

const MOCK_PHONE_NAME = "Android Phone";

export class MockPairingService implements PairingService {
  private _state: Writable<PairingState> = writable({ status: "idle" });
  readonly state: Readable<PairingState> = this._state;

  private timer: ReturnType<typeof setTimeout> | null = null;

  get current(): PairingState {
    return get(this._state);
  }

  async start(): Promise<void> {
    this.cancelTimer();
    if (
      this.current.status !== "idle" &&
      this.current.status !== "failed" &&
      this.current.status !== "cancelled"
    ) {
      return;
    }

    this._state.set({ status: "starting" });

    // Mock: start the WebSocket server.
    await this.sleep(MOCK_SERVER_START_MS);
    // Read the state into a local after the await so control-flow narrowing
    // stays sound across the suspension point.
    const afterStart = this.current;
    if (afterStart.status === "cancelled") {
      return; // cancelled while the server was starting
    }

    const payload = mockConnectionDetails();
    this._state.set({ status: "waiting", payload, startedAt: Date.now() });

    // Mock: the phone connects (or fails) after a delay. The real backend
    // emits phone-connected / phone-disconnected events instead.
    await this.sleep(MOCK_PHONE_CONNECT_MS);
    const afterWait = this.current;
    if (afterWait.status === "cancelled") {
      return; // cancelled while waiting
    }

    if (Math.random() < MOCK_FAILURE_CHANCE) {
      this._state.set({
        status: "failed",
        error:
          "Connection timed out. Make sure your phone is on the same Wi-Fi " +
          "network and try again.",
      });
    } else {
      this._state.set({
        status: "connected",
        phoneName: MOCK_PHONE_NAME,
        connectedAt: Date.now(),
      });
    }
  }

  async stop(): Promise<void> {
    this.cancelTimer();
    const state = this.current;
    if (state.status === "idle") {
      return;
    }
    if (state.status === "connected") {
      // Treating cancel from a connected session as a disconnect.
      await this.disconnect();
      return;
    }

    this._state.set({ status: "cancelled" });

    // Briefly show the cancelled state so the user sees the acknowledgement.
    await this.sleep(600);
    if (this.current.status === "cancelled") {
      this._state.set({ status: "idle" });
    }
  }

  async disconnect(): Promise<void> {
    this.cancelTimer();
    if (this.current.status !== "connected") {
      return;
    }

    // Mock: drop the connection to the phone.
    await this.sleep(400);
    this._state.set({ status: "idle" });
  }

  private sleep(ms: number): Promise<void> {
    return new Promise((resolve) => {
      this.timer = setTimeout(resolve, ms);
    });
  }

  private cancelTimer(): void {
    if (this.timer !== null) {
      clearTimeout(this.timer);
      this.timer = null;
    }
  }
}

export const pairingService = new MockPairingService();
