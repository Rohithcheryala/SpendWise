// Ambient type declarations for the `qrcode` package, which ships without
// its own TypeScript declarations.
//
// Only the surface used by the device-pairing flow is declared here:
//
//   import QRCode from "qrcode";
//   await QRCode.toString(JSON.stringify(payload), { type: "svg", ... })
declare module "qrcode" {
  interface QrCodeSvgOptions {
    type: "svg";
    margin?: number;
    width?: number;
    color?: {
      dark: string;
      light: string;
    };
  }

  interface QrCodeModule {
    toString(text: string, options: QrCodeSvgOptions): Promise<string>;
  }

  const qrcode: QrCodeModule;
  export default qrcode;
}