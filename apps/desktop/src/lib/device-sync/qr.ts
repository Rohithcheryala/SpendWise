// QR payload generation for the device-pairing flow.
//
// The payload is rendered as a QR code so the Android phone can discover the
// desktop's WebSocket endpoint. Generation is kept in this isolated module so
// it can later consume connection details supplied by the Rust backend
// instead of mock values.

import QRCode from "qrcode";

export interface QrPayload {
  /** Human-readable desktop name shown to the user (e.g. "My Mac"). */
  device_name: string;
  /** Local IPv4 address of the desktop pairing server. */
  ip: string;
  /** TCP port the desktop pairing server listens on. */
  port: number;
  protocol: "ws";
}

export interface QrOptions {
  size?: number;
  margin?: number;
}

const MOCK_PAYLOAD: QrPayload = {
  device_name: "My Mac",
  ip: "192.168.1.10",
  port: 7878,
  protocol: "ws",
};

/**
 * Mock connection details for the desktop.
 *
 * Temporary stand-in until the backend supplies the actual device name, IP
 * and port of the running WebSocket server.
 */
export function mockConnectionDetails(): QrPayload {
  return { ...MOCK_PAYLOAD };
}

/**
 * Renders a pairing payload to an SVG string, ready to be embedded in the page.
 *
 * Uses the `qrcode` library so the QR code is real (not a placeholder image)
 * and scannable by the phone.
 */
export async function generateQrSvg(
  payload: QrPayload,
  options: QrOptions = {},
): Promise<string> {
  const { size = 300, margin = 2 } = options;
  return QRCode.toString(JSON.stringify(payload), {
    type: "svg",
    margin,
    width: size + margin * 2,
    color: {
      dark: "#0175C2",
      light: "#ffffff",
    },
  });
}
