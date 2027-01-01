import { mount } from "svelte";
import Pill from "./Pill.svelte";
import "@fontsource-variable/inter";
import "./tokens.css";

mount(Pill, { target: document.getElementById("app")! });
