# Memovision - Project Status

**Last Updated:** January 11, 2026
**Project Type:** Web Application (Rust + Axum backend, React frontend)
**Location:** `/home/daniel/projects/memovision/`

---

## 🎯 Project Overview

Memovision is a web application for storing and retrieving daily images and videos. Users can upload media files, which are automatically organized by date, searchable by tags and date ranges, with thumbnail generation.

**Architecture Decision:** Originally started as a Tauri desktop app, pivoted to web app per user request.

---

## ✅ Completed Phases

### **Phase 1: Project Setup (Web App)**
- ✅ Converted from Tauri desktop app to Axum web server
- ✅ Project structure created with Rust backend + React frontend
- ✅ Dependencies configured (Axum, SQLite, image processing, React)
- ✅ Basic placeholder UI components created

**Key Files:**
- `src-tauri/Cargo.toml` - Rust dependencies
- `package.json` - Frontend dependencies
- `src-tauri/src/main.rs` - Web server entry point
- `src/App.tsx` - React app entry

### **Phase 2: Database Layer**
- ✅ SQLite database with schema versioning system
- ✅ Complete data models (MediaItem, Tag, MediaTag)
- ✅ Full CRUD operations for media and tags
- ✅ Database stored at `./data/memovision.db`

**Key Files:**
- `src-tauri/src/db/schema.rs` - Database schema & migrations
- `src-tauri/src/db/queries.rs` - All CRUD operations
- `src-tauri/src/db/mod.rs` - Database manager with connection pooling
- `src-tauri/src/models/media.rs` - MediaItem & MediaType models
- `src-tauri/src/models/tag.rs` - Tag model

**Database Schema:**
```sql
media_items:
- id, filename, file_path, media_type
- file_size, created_at, imported_at
- latitude, longitude, exif_data
- thumbnail_path, width, height, duration

tags:
- id, name, created_at

media_tags:
- media_id, tag_id (junction table)
```

### **Phase 3: File Storage System**
- ✅ Date-based file organization: `./data/media/{YYYY}/{MM}/{DD}/`
- ✅ Thumbnail generation for images (300px, maintains aspect ratio)
- ✅ File upload via multipart form data
- ✅ Static file serving at `/media/*`
- ✅ Storage manager with file lifecycle management
- ✅ Enhanced delete to remove files from storage

**Key Files:**
- `src-tauri/src/storage/manager.rs` - Storage manager with all file operations
- `src-tauri/src/api/upload.rs` - File upload endpoint
- `src-tauri/src/api/media.rs` - Media REST API routes
- `src-tauri/src/api/tags.rs` - Tag REST API routes

**Storage Structure:**
```
./data/
├── memovision.db
└── media/
    ├── {YYYY}/{MM}/{DD}/
    │   └── {timestamp}_{uuid}.{ext}
    └── thumbnails/
        └── thumb_{filename}_300.jpg
```

### **Phase 4: EXIF Metadata Extraction**
- ✅ EXIF extraction module implemented in `src-tauri/src/metadata/exif.rs`
- ✅ GPS coordinates (latitude/longitude) extraction with hemisphere support
- ✅ Camera info (make, model) extraction
- ✅ Original capture date/time extraction
- ✅ Image dimensions extraction from EXIF
- ✅ Additional metadata: ISO, exposure time, f-number, focal length
- ✅ Integrated with upload endpoint to auto-populate EXIF fields
- ✅ Graceful handling of missing EXIF data (returns empty data)
- ✅ EXIF data stored as JSON in database

**Key Files:**
- `src-tauri/src/metadata/exif.rs` - EXIF extraction with comprehensive metadata support
- `src-tauri/src/api/upload.rs` - Updated to extract and store EXIF data on upload

**Features:**
- Extracts GPS coordinates in decimal degrees format
- Applies hemisphere corrections (N/S, E/W)
- Uses EXIF date_taken as created_at if available
- Prefers EXIF dimensions over image crate fallback
- Stores complete EXIF data as JSON blob for future use
- Unit tests for GPS and datetime parsing

### **Phase 5: Frontend API Integration**
- ✅ API client service created with axios (`src/services/api.ts`)
- ✅ React Query set up for data fetching and caching
- ✅ Custom hooks for media and tag operations
- ✅ MediaUpload component with drag-and-drop functionality
- ✅ MediaGallery component with real data fetching
- ✅ Full CRUD operations from frontend
- ✅ Image thumbnails display in gallery
- ✅ Media detail modal with full metadata display
- ✅ Real-time upload progress and status feedback
- ✅ Delete functionality with confirmation

**Key Files:**
- `src/services/api.ts` - Axios-based API client with all REST endpoints
- `src/hooks/useMedia.ts` - React Query hooks for media operations
- `src/hooks/useTags.ts` - React Query hooks for tag operations
- `src/main.tsx` - React Query client provider setup
- `src/components/MediaUpload.tsx` - Functional file upload with drag-drop
- `src/components/MediaGallery.tsx` - Gallery with thumbnail grid and detail modal

**Features:**
- Drag-and-drop file upload
- Multiple file upload support
- Thumbnail preview in gallery grid
- Click to view full-size media
- Delete media with confirmation
- Media metadata display (size, dates, dimensions, GPS location)
- Loading and error states
- Auto-refresh after upload/delete
- React Query caching for performance

### **Phase 6: Search Functionality UI**
- ✅ Date range picker with start/end date selection
- ✅ Media type filter (All/Image/Video)
- ✅ Tag selector with multi-select functionality
- ✅ Visual feedback for selected filters
- ✅ Search button (enabled only when filters are active)
- ✅ Clear filters button
- ✅ Integrated with backend search API endpoints
- ✅ Date range search using timestamps
- ✅ Tag-based filtering
- ✅ Client-side media type filtering
- ✅ Conditional query execution (only fetches when needed)

**Key Files:**
- `src/components/SearchBar.tsx` - Complete search UI with filters
- `src/components/MediaGallery.tsx` - Updated to accept and apply search filters
- `src/App.tsx` - Search state management and filter coordination
- `src/hooks/useMedia.ts` - Updated with enabled parameter for conditional queries
- `src/hooks/useTags.ts` - Updated with enabled parameter

**Features:**
- Date range selection with native date inputs
- Multi-select tag filtering with visual checkmarks
- Media type toggle buttons (All/Image/Video)
- Smart query optimization (only fetches data when filters active)
- Combined filtering (date + tags + media type)
- Responsive filter UI
- Clear indication of active filters

### **Phase 7: Tag Management UI**
- ✅ Tag Manager component with full CRUD operations
- ✅ Create new tags with inline form
- ✅ Delete tags with confirmation
- ✅ Tag table display with creation dates
- ✅ Tag assignment in media detail modal
- ✅ Add/remove tags from media items
- ✅ Display current tags on media with remove buttons
- ✅ Show available tags to add
- ✅ Backend API endpoints for tag operations
- ✅ React Query hooks for tag assignment operations

**Key Files:**
- `src/components/TagManager.tsx` - Complete tag CRUD interface
- `src/components/MediaGallery.tsx` - Updated with tag assignment in detail modal
- `src/api/media.rs` - New endpoints for tag assignment (`/:id/tags/:tag_id`, `/:id/tags`)
- `src/services/api.ts` - Frontend API functions for tag operations
- `src/hooks/useMedia.ts` - Hooks for tag assignment (useMediaTags, useAddTagToMedia, useRemoveTagFromMedia)
- `src/App.tsx` - Added Tags navigation tab

**Features:**
- Create tags with inline form (no page reload)
- Delete tags with confirmation dialog
- Assign multiple tags to any media item
- Remove tags from media items
- Visual tag badges with close buttons
- Real-time updates with React Query
- Tag assignment interface in media detail modal
- Filter available tags (don't show already assigned tags)

**API Endpoints Added:**
- `POST /api/media/:id/tags/:tag_id` - Add tag to media
- `DELETE /api/media/:id/tags/:tag_id` - Remove tag from media
- `GET /api/media/:id/tags` - Get all tags for a media item

### **Phase 8: Polish & UX Improvements**
- ✅ Toast notification system implemented
- ✅ Success/error toasts for upload operations
- ✅ Success/error toasts for tag create/delete
- ✅ Success/error toasts for media delete
- ✅ Success/error toasts for tag assignment/removal
- ✅ Keyboard shortcuts (Escape to close modals)
- ✅ Image lazy loading for performance optimization

**Key Files:**
- `src/components/Toast.tsx` - Toast notification component with useToast hook
- `src/components/MediaUpload.tsx` - Integrated toast notifications
- `src/components/TagManager.tsx` - Integrated toast notifications
- `src/components/MediaGallery.tsx` - Integrated toast notifications + lazy loading + Escape key handler

**Features:**
- Toast notifications with 3 types (success, error, info)
- Auto-dismiss after 3 seconds
- Manual close button
- Slide-in animation
- Keyboard shortcut: Escape to close media detail modal
- Lazy loading for gallery images (improves performance with many images)
- Better user feedback for all CRUD operations

---

## 🚀 How To Run

### **Start Backend (Terminal 1):**
```bash
cd /home/daniel/projects/memovision
npm run dev:backend

# Or manually:
cd src-tauri
cargo run
```
Server runs on: `http://localhost:3000`

### **Start Frontend (Terminal 2):**
```bash
cd /home/daniel/projects/memovision
npm run dev
```
Frontend runs on: `http://localhost:5173`

### **Test Backend:**
```bash
# Health check
curl http://localhost:3000/health

# List media
curl http://localhost:3000/api/media

# Upload file
curl -X POST http://localhost:3000/api/upload \
  -F "file=@/path/to/image.jpg"

# Get uploaded file
curl http://localhost:3000/media/2026/01/10/{filename}.jpg
```

---

## 📡 API Endpoints

### **System**
- `GET /health` - Health check

### **Media**
- `GET /api/media` - List all media (supports `?limit=N&offset=N`)
- `GET /api/media/:id` - Get single media item
- `DELETE /api/media/:id` - Delete media (removes files + DB record)
- `GET /api/media/search/date?start_date=X&end_date=Y` - Search by date range
- `POST /api/upload` - Upload media file (multipart/form-data)

### **Tags**
- `GET /api/tags` - List all tags
- `GET /api/tags/:id` - Get single tag
- `POST /api/tags` - Create tag (JSON body: `{name: "vacation"}`)
- `DELETE /api/tags/:id` - Delete tag
- `GET /api/tags/:id/media` - Get all media with this tag

### **File Serving**
- `GET /media/{year}/{month}/{day}/{filename}` - Serve media files
- `GET /media/thumbnails/{filename}` - Serve thumbnails

---

## 🏗️ Project Structure

```
memovision/
├── src-tauri/              # Rust backend
│   ├── src/
│   │   ├── main.rs         # HTTP server entry point
│   │   ├── api/            # REST API routes
│   │   │   ├── mod.rs      # Router setup
│   │   │   ├── health.rs   # Health check
│   │   │   ├── upload.rs   # File upload (AppState defined here)
│   │   │   ├── media.rs    # Media CRUD endpoints
│   │   │   └── tags.rs     # Tag CRUD endpoints
│   │   ├── db/             # Database layer
│   │   │   ├── mod.rs      # Database manager
│   │   │   ├── schema.rs   # Schema & migrations
│   │   │   └── queries.rs  # CRUD operations
│   │   ├── models/         # Data models
│   │   │   ├── mod.rs
│   │   │   ├── media.rs    # MediaItem, MediaType
│   │   │   └── tag.rs      # Tag, MediaTag
│   │   ├── storage/        # File storage
│   │   │   ├── mod.rs
│   │   │   └── manager.rs  # StorageManager (complete)
│   │   ├── metadata/       # EXIF extraction (TODO: Phase 4)
│   │   │   ├── mod.rs
│   │   │   └── exif.rs     # (placeholder)
│   │   └── commands/       # (unused - was for Tauri)
│   └── Cargo.toml
├── src/                    # React frontend
│   ├── App.tsx             # Main app with placeholder UI
│   ├── components/         # React components
│   │   ├── MediaUpload.tsx
│   │   ├── MediaGallery.tsx
│   │   └── SearchBar.tsx
│   ├── types/              # TypeScript types
│   │   └── index.ts        # MediaItem, Tag, SearchFilter
│   └── (services, hooks not yet connected to API)
├── data/                   # Local storage (created at runtime)
│   ├── memovision.db       # SQLite database
│   └── media/              # Uploaded files
├── package.json
├── README.md
└── STATUS.md (this file)
```

---

## 🔧 Key Technical Details

### **Backend State Management**
```rust
// AppState is defined in src-tauri/src/api/upload.rs
pub struct AppState {
    pub db: Database,
    pub storage: StorageManager,
}
```
State is shared across all API handlers via Axum's `State` extractor.

### **File Upload Flow**
1. Client sends multipart form data to `/api/upload`
2. File saved to temp location
3. StorageManager stores file in date-based directory
4. Thumbnail generated (if image)
5. Database record created
6. Returns MediaItem JSON with file paths

### **Database Connection**
- SQLite with `Arc<Mutex<Connection>>` for thread-safe sharing
- Foreign keys enabled
- Schema versioning with migrations table

### **Storage Manager Features**
- Date-based organization: `{base}/YYYY/MM/DD/`
- Unique filenames: `{timestamp}_{uuid}.{ext}`
- Thumbnail generation: 300px max, Lanczos3 filter
- Media type detection from file extension
- File deletion with thumbnail cleanup

---

## 📋 Next Phases

### **Phase 9: Additional Polish** (Optional)
**Goal:** Further improve UX and features

**Tasks:**
1. Add loading skeleton states for better perceived performance
2. Virtual scrolling for large galleries (>1000 items)
3. Add settings page (storage location, import behavior)
4. Statistics dashboard (total media, storage used)
5. Export functionality (backup media with metadata)
6. End-to-end testing suite

### **Future Enhancements**
- AI-powered image search (CLIP embeddings)
- Video thumbnail extraction
- Bulk tag operations
- Location-based search with maps
- User authentication
- Multi-user support
- Mobile app version
- Cloud storage integration

---

## 🧪 Testing Status

**Backend:**
- ✅ Health check works
- ✅ File upload works (tested with curl)
- ✅ File storage works (date-based directories created)
- ✅ File serving works
- ✅ Database CRUD operations work
- ✅ Media list endpoint works
- ✅ Thumbnail generation implemented
- ✅ EXIF extraction implemented and integrated
- ✅ EXIF data stored as JSON in database
- ⚠️  EXIF extraction tested with integration test, ready for real image testing

**Frontend:**
- ✅ React app renders correctly
- ✅ Connected to backend API via axios
- ✅ File upload functionality working (drag-drop + file picker)
- ✅ Data fetching with React Query working
- ✅ MediaGallery displays real media from API
- ✅ Thumbnail display working
- ✅ Media detail modal working
- ✅ Delete functionality working
- ✅ Search by date range working
- ✅ Search by tags working
- ✅ Media type filtering working
- ✅ Combined search filters working
- ✅ Tag creation/deletion UI working
- ✅ Tag assignment to media working
- ✅ Tag display on media items working
- ✅ Toast notifications working for all operations
- ✅ Keyboard shortcuts working (Escape to close modal)
- ✅ Image lazy loading working

---

## ⚠️ Known Issues / TODOs

1. **Combined tag filters use only first tag** - Multi-tag AND/OR filtering needs backend support
2. **EXIF extraction needs testing with real images** - Tested with integration test, ready for real photos
3. **Video thumbnail extraction not implemented** - Future enhancement
4. **No user authentication** - Intentionally simple for now
5. **CORS set to `allow_all`** - Fine for local dev, needs restriction for production
6. **No virtual scrolling** - Large galleries may be slow (only noticeable with >1000 images)

---

## 💡 How To Resume After Session Reset

When starting a new session, tell Claude:

> "I'm working on Memovision at `/home/daniel/projects/memovision/`.
> Please read STATUS.md to understand the current state.
> We completed Phases 1-8 (setup, database, file storage, EXIF, frontend, search, tags, polish).
> The application is fully functional. Let me know if you want to add any Phase 9 features."

Claude will:
1. Read this file
2. Understand what's done
3. Continue from where we left off

---

## 📦 Dependencies

### **Rust (Cargo.toml)**
- `axum` 0.7 - Web framework (with multipart feature)
- `tower-http` 0.5 - HTTP middleware (CORS, static files)
- `tokio` 1.x - Async runtime
- `rusqlite` 0.31 - SQLite (with bundled feature)
- `serde` / `serde_json` - JSON serialization
- `chrono` 0.4 - Date/time handling
- `image` 0.25 - Image processing
- `kamadak-exif` 0.5 - EXIF extraction
- `uuid` 1.6 - Unique ID generation
- `anyhow` - Error handling
- `tracing` / `tracing-subscriber` - Logging
- `tempfile` 3.10 - Temporary file handling

### **Frontend (package.json)**
- `react` / `react-dom` 19.x
- `@tanstack/react-query` 5.x - Data fetching
- `react-router-dom` 6.x - Routing
- `date-fns` 3.x - Date formatting
- `axios` 1.x - HTTP client
- `vite` 5.x - Build tool
- `typescript` 5.8.x

---

## 🎓 Architecture Decisions

1. **Why Web App over Desktop?**
   - User specifically requested web app
   - Easier deployment and access
   - Can add multi-user support later

2. **Why SQLite over PostgreSQL?**
   - Simpler setup for local development
   - Single file database
   - Can migrate to PostgreSQL later if needed

3. **Why Axum over Actix/Rocket?**
   - Modern, built on Tokio
   - Great ergonomics with extractors
   - Excellent performance

4. **Why Date-Based Storage?**
   - Natural organization for daily media
   - Easy to backup by date range
   - Prevents directory overflow

5. **Why No Authentication Yet?**
   - Keeping it simple for MVP
   - Local development focus
   - Easy to add JWT later

---

## 📞 Quick Commands Reference

```bash
# Start backend
npm run dev:backend

# Start frontend
npm run dev

# Build backend (release)
npm run build:backend

# Build frontend
npm run build

# Test upload
curl -X POST http://localhost:3000/api/upload -F "file=@image.jpg"

# List media
curl http://localhost:3000/api/media

# Create tag
curl -X POST http://localhost:3000/api/tags \
  -H "Content-Type: application/json" \
  -d '{"name":"vacation","created_at":1234567890}'

# Reset database (nuclear option)
rm ./data/memovision.db
# Restart backend to reinitialize
```

---

**Phase 8 completed! Polish and UX improvements implemented!** 🎉

**Working Features:**
- ✅ Full-stack web application running
- ✅ File upload with drag-and-drop (frontend → backend)
- ✅ EXIF metadata extraction on upload
- ✅ Thumbnail generation
- ✅ Media gallery with real data
- ✅ Media detail view with metadata
- ✅ Delete functionality
- ✅ Date range search
- ✅ Tag-based filtering (multi-select)
- ✅ Media type filtering (All/Image/Video)
- ✅ Combined search filters
- ✅ Tag creation and deletion
- ✅ Tag assignment to media items
- ✅ Tag display on media
- ✅ **Toast notifications for all operations**
- ✅ **Keyboard shortcuts (Escape to close modals)**
- ✅ **Image lazy loading**
- ✅ Date-based file organization
- ✅ SQLite database storage

**Memovision is now a polished, fully functional media management application!**

The core functionality is complete and ready to use. Optional Phase 9 improvements (skeletons, virtual scrolling, settings) can be added later if needed.
