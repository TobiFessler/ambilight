# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Web frontend for the Ambilight-Rust controller. React/TypeScript app that controls LED strip settings via REST API.

## Commands

```bash
npm run dev           # Start dev server (port 5173)
npm run build         # Type-check and build for production
npm run lint          # ESLint
npm run lint:fix      # ESLint with auto-fix
npm run format        # Prettier format
npm run format:check  # Prettier check
npm run type-check    # TypeScript type checking only
```

## Architecture

```
React App (Redux Toolkit Query)
  → ambilightApi         # RTK Query API slice
  → ControlPanel         # Main UI component
  → Rust backend         # API at localhost:7865 (proxied via Vite)
```

**API Endpoints** (proxied `/api` → `http://127.0.0.1:7865`):

- `GET /api/status` - Current state (enabled, mode, brightness, solid_color)
- `POST /api/power` - Toggle on/off
- `POST /api/brightness` - Set brightness (0-255)
- `POST /api/solid-color` - Set RGB color
- `POST /api/mode` - Set mode ("ambilight" | "solid")

## Project Structure

```
src/
├── app/
│   ├── store.ts              # Redux store configuration
│   ├── hooks.ts              # Typed Redux hooks
│   └── api/ambilightApi.ts   # RTK Query API definition
├── features/control/
│   ├── ControlPanel.tsx      # Main control panel
│   └── components/           # PowerToggle, ModeSelector, BrightnessSlider, ColorPicker
├── components/ui/            # shadcn/ui components (Button, Card, Slider, Switch, etc.)
└── lib/utils.ts              # cn() utility for Tailwind class merging
```

## Key Patterns

- **RTK Query** for API state - auto-caching with tag invalidation
- **Polling**: Status endpoint polled every 2s for live updates
- **shadcn/ui**: Components in `src/components/ui/` use Radix primitives
- **Path alias**: `@/` maps to `src/`

## Adding UI Components

When asked for a base UI component that doesn't exist in the project yet:

1. First use Exa to check if shadcn/ui offers this component
2. If available, install it via `npx shadcn@latest add <component-name>`
3. Only create custom components if shadcn doesn't provide one

## Style Guidelines

- No emojis in code or comments
- Use Tailwind CSS variables: `var(--primary)`, `var(--destructive)`, etc.
- shadcn components use `class-variance-authority` for variants

## Development Notes

The Rust backend must be running on port 7865 for the UI to function. Vite proxies `/api` requests automatically in dev mode.
