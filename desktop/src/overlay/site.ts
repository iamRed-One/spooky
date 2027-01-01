// The website's demo: `npm run site` bundles this into site/overlay.js.
import { overlay } from "./engine";
import { wisp } from "./wisp";

export default (canvas: HTMLCanvasElement) => overlay(canvas, wisp);
