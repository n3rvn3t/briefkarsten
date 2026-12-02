import { mount } from "svelte";
import App from "./App.svelte";
import ComposeWindow from "./lib/ComposeWindow.svelte";
import "./app.css";

// Losgelöster Editor: eigenes Fenster mit nur dem Mail-Editor.
const compose = new URLSearchParams(location.search).has("compose");
export default mount(compose ? ComposeWindow : App, { target: document.getElementById("app")! });
