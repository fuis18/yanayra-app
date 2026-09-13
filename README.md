# Yanayra Tauri App

Aplicación de escritorio construida con **React + Vite + Tailwind + Tauri + Bun**.

<![Screenshot](./assets/img-yanaira.png)

## 🧱 Stack

- React + TypeScript
- Vite
- TailwindCSS + shadcn/ui
- Tauri (Rust)
- Bun

## Dependencias

```sh
bun create vite Yanayra --template react-ts
cd Yanayra
```

```sh
bun add -D esbuild
bun add -D tailwindcss @tailwindcss/vite
bun add -D shadcn-ui
bun add react-hook-form zod
```

_**vite.config.ts**_

```ts
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [react(), tailwindcss()],
  resolve: {
    alias: {
      "@": "/src",
    },
  },
});
```

**tsconfig.json**

```json
{
  "files": [],
  "references": [
    { "path": "./tsconfig.app.json" },
    { "path": "./tsconfig.node.json" }
  ],
  "compilerOptions": {
    "baseUrl": ".",
    "paths": {
      "@/*": ["./src/*"]
    }
  }
}
```

**src/index.css**

```css
@import "tailwindcss";
@import "tw-animate-css";
```

```sh
bunx shadcn init
bunx --bun shadcn@latest add form input button
```

## As a App

```sh
bun add -D @tauri-apps/cli@latest
bun add @tauri-apps/api

bun tauri init
bun tauri dev

bun dev --host
```
