import type { OverlayName } from "../api";
import { type Overlay, overlay } from "./engine";
import { fireflies } from "./fireflies";
import { galley } from "./galley";
import { orb } from "./orb";
import { wisp } from "./wisp";

export const overlayNames: Record<OverlayName, string> = { wisp: "Wisp", orb: "Crystal ball", galley: "Galley", fireflies: "Fireflies" };

const looks = { wisp, orb, galley, fireflies };

/** Starts drawing the chosen overlay into `canvas`. */
export const show = (canvas: HTMLCanvasElement, name: OverlayName): Overlay => overlay(canvas, looks[name]);
