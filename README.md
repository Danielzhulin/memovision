# Memovision

A web application for storing and retrieving daily images and videos, built with Rust (Axum) backend and React frontend.

## Tech Stack

**Backend:**
- Rust + Axum (web framework)
- SQLite (database)
- Image processing (thumbnail generation, EXIF extraction)

**Frontend:**
- React + TypeScript
- Vite (build tool)
- React Query (data fetching)
- TailwindCSS (styling)

## Project Structure

```
memovision/
├── src-tauri/          # Rust backend (Axum API server)
│   ├── src/
│   │   ├── api/        # REST API routes
│   │   ├── db/         # Database layer (SQLite)
│   │   ├── models/     # Data models
│   │   ├── storage/    # File storage management
│   │   └── metadata/   # EXIF extraction
├── src/                # React frontend
│   ├── components/     # React components
│   ├── hooks/          # Custom hooks
│   ├── services/       # API client
│   └── types/          # TypeScript types
└── data/               # Local data storage
    └── memovision.db   # SQLite database
```

## Prerequisites

- **Rust** (1.70+)
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```

- **Node.js** (18+)
  ```bash
  # Install via nvm, apt, or from nodejs.org
  ```

## Getting Started

### 1. Install Dependencies

```bash
# Install frontend dependencies
npm install
```

### 2. Run the App

**Option A: Run in two terminals (recommended for development)**

Terminal 1 - Backend:
```bash
npm run dev:backend
```

Terminal 2 - Frontend:
```bash
npm run dev
```

**Option B: Run manually**

```bash
# Backend (Terminal 1)
cd src-tauri
cargo run

# Frontend (Terminal 2)
npm run dev
```

### 3. Access the App

- **Frontend**: http://localhost:5173
- **Backend API**: http://localhost:3000
- **Health Check**: http://localhost:3000/health

## API Endpoints

### Media
- `GET /api/media` - Get all media items
- `GET /api/media/:id` - Get single media item
- `POST /api/media` - Create media item
- `DELETE /api/media/:id` - Delete media item
- `GET /api/media/search/date?start_date=X&end_date=Y` - Search by date

### Tags
- `GET /api/tags` - Get all tags
- `GET /api/tags/:id` - Get single tag
- `POST /api/tags` - Create tag
- `DELETE /api/tags/:id` - Delete tag
- `GET /api/tags/:id/media` - Get media with tag

## Development

### Build for Production

```bash
# Build frontend
npm run build

# Build backend
npm run build:backend
```

### Database

The SQLite database is stored in `./data/memovision.db` by default.

To reset the database:
```bash
rm ./data/memovision.db
# Restart the backend to reinitialize
```

## Current Status

✅ **Phase 1**: Project setup complete
✅ **Phase 2**: Database layer complete
- SQLite database with migrations
- CRUD operations for media and tags
- REST API endpoints

🚧 **Next Phases**:
- Phase 3: File storage & thumbnail generation
- Phase 4: EXIF metadata extraction
- Phase 5: Frontend integration with API
- Phase 6: Search functionality
- Phase 7: Tag management UI

## Features (Planned)

- 📸 Upload and store images/videos
- 🗂️ Automatic organization by date
- 🔍 Search by date, tags, and location
- 🏷️ Tag management
- 📍 GPS location data from EXIF
- 🖼️ Thumbnail generation
- 🤖 AI-powered search (future enhancement)

## License

MIT
