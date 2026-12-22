import svelte from "eslint-plugin-svelte";
import tseslint from "typescript-eslint";

export default tseslint.config(
  {
    ignores: [
      "dist",
      "node_modules",
      "src-tauri",
      "research",
      "browser-extension",
      "icon-build.cjs",
      "installer/ui/dist",
      "installer/target",
      "site/dist",
    ],
  },
  ...tseslint.configs.recommended,
  ...svelte.configs["flat/recommended"],
  {
    files: ["**/*.svelte", "**/*.svelte.ts"],
    languageOptions: { parserOptions: { parser: tseslint.parser, extraFileExtensions: [".svelte"] } },
  },
  { rules: { "@typescript-eslint/no-explicit-any": "error", "no-console": "error" } },
);
