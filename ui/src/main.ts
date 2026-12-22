import { mount } from "svelte";
import App from "./App.svelte";
import ComposeWindow from "./lib/ComposeWindow.svelte";
import "./app.css";
import { installTooltips } from "./lib/tooltip";
import { gpuActive } from "./lib/api";

// Ohne Hardwarebeschleunigung zeichnet der Prozessor jedes Bild: dann alle Animationen aus.
void gpuActive().then((on) => { if (!on) document.documentElement.dataset.motion = "off"; }).catch(() => {});

installTooltips();

// Losgelöster Editor: eigenes Fenster mit nur dem Mail-Editor.
const compose = new URLSearchParams(location.search).has("compose");
export default mount(compose ? ComposeWindow : App, { target: document.getElementById("app")! });
