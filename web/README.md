# Ambilight Web Dashboard

React control panel for the Ambilight desktop app. Provides a web UI to control LED brightness, colors, and modes.

## Requirements

- Node.js 18+
- Desktop app running on port 7865

## Quick Start

```bash
# Install dependencies
npm install

# Start dev server (http://localhost:5173)
npm run dev
```

**Note**: The desktop app must be running for the UI to work. Vite proxies `/api` requests to `localhost:7865`.

## Build for Production

```bash
npm run build
```

The built files in `dist/` are served by the desktop app when `web_dir` is configured in `config.toml`.

## Scripts

| Command | Description |
|---------|-------------|
| `npm run dev` | Start dev server (port 5173) |
| `npm run build` | Type-check and build for production |
| `npm run preview` | Preview production build |
| `npm run lint` | Run ESLint |
| `npm run lint:fix` | Run ESLint with auto-fix |
| `npm run format` | Format with Prettier |
| `npm run type-check` | TypeScript type checking |

## Features

- **Power toggle**: Turn LEDs on/off
- **Mode selector**: Switch between Ambilight and Solid color modes
- **Brightness slider**: Adjust LED brightness (0-255)
- **Color picker**: Set solid color (RGB)
- **Live status**: Polls backend every 2 seconds

## Tech Stack

- **React 19** with TypeScript
- **Vite** for dev server and builds
- **Redux Toolkit Query** for API state management
- **shadcn/ui** + Radix UI for components
- **Tailwind CSS** for styling

## API Endpoints

The UI communicates with the desktop app via REST API:

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/api/status` | GET | Current state |
| `/api/power` | POST | Toggle on/off |
| `/api/brightness` | POST | Set brightness |
| `/api/mode` | POST | Set mode ("ambilight" / "solid") |
| `/api/solid-color` | POST | Set RGB color |

## Project Structure

```
src/
├── app/
│   ├── store.ts              # Redux store
│   ├── hooks.ts              # Typed hooks
│   └── api/ambilightApi.ts   # RTK Query API
├── features/control/
│   ├── ControlPanel.tsx      # Main UI
│   └── components/           # UI controls
├── components/ui/            # shadcn/ui components
└── lib/utils.ts              # Utilities
```

## License

MIT
