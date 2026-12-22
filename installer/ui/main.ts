import { mount } from "svelte";
import "@fontsource/lexend/latin-300.css";
import "@fontsource/lexend/latin-400.css";
import "@fontsource/lexend/latin-500.css";
import "@fontsource/lexend/latin-600.css";
import "@fontsource/lexend/latin-700.css";
import Setup from "./Setup.svelte";

const target = document.getElementById("app");
if (target) mount(Setup, { target });
