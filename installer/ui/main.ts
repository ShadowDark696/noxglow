import { mount } from "svelte";
import "@fontsource/inter/latin-400.css";
import "@fontsource/inter/latin-600.css";
import "@fontsource/inter/latin-800.css";
import "@/styles/glass.css";
import Setup from "./Setup.svelte";

const target = document.getElementById("app");
if (target) mount(Setup, { target });
