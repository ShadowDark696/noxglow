import { mount } from "svelte";
import "@fontsource/fraunces/latin-300.css";
import "@fontsource/fraunces/latin-300-italic.css";
import "@fontsource/fraunces/latin-400-italic.css";
import "@fontsource/sofia-sans-extra-condensed/latin-500.css";
import "@fontsource/sofia-sans-extra-condensed/latin-600.css";
import "@/styles/glass.css";
import Setup from "./Setup.svelte";

const target = document.getElementById("app");
if (target) mount(Setup, { target });
