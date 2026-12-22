import { mount } from "svelte";
import "@fontsource/gloock/latin-400.css";
import "@fontsource/libre-franklin/latin-300.css";
import "@fontsource/libre-franklin/latin-400.css";
import "@fontsource/libre-franklin/latin-500.css";
import Setup from "./Setup.svelte";

const target = document.getElementById("app");
if (target) mount(Setup, { target });
