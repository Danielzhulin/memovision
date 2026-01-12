import { useState } from 'react';
import { MediaUpload } from './components/MediaUpload';
import { MediaGallery } from './components/MediaGallery';
import { SearchBar, SearchFilters } from './components/SearchBar';
import { TagManager } from './components/TagManager';
import './App.css';

type View = 'gallery' | 'upload' | 'tags';

function App() {
  const [currentView, setCurrentView] = useState<View>('gallery');
  const [searchFilters, setSearchFilters] = useState<SearchFilters | null>(null);

  const handleSearch = (filters: SearchFilters) => {
    setSearchFilters(filters);
  };

  const handleClearSearch = () => {
    setSearchFilters(null);
  };

  return (
    <div style={{ height: '100vh', display: 'flex', flexDirection: 'column' }}>
      {/* Header */}
      <header style={{
        padding: '16px 24px',
        borderBottom: '1px solid #ddd',
        display: 'flex',
        justifyContent: 'space-between',
        alignItems: 'center'
      }}>
        <h1 style={{ margin: 0, fontSize: '24px' }}>Memovision</h1>
        <nav style={{ display: 'flex', gap: '12px' }}>
          <button
            onClick={() => setCurrentView('gallery')}
            style={{
              padding: '8px 16px',
              cursor: 'pointer',
              backgroundColor: currentView === 'gallery' ? '#007bff' : '#fff',
              color: currentView === 'gallery' ? '#fff' : '#000',
              border: '1px solid #ddd',
              borderRadius: '4px'
            }}
          >
            Gallery
          </button>
          <button
            onClick={() => setCurrentView('upload')}
            style={{
              padding: '8px 16px',
              cursor: 'pointer',
              backgroundColor: currentView === 'upload' ? '#007bff' : '#fff',
              color: currentView === 'upload' ? '#fff' : '#000',
              border: '1px solid #ddd',
              borderRadius: '4px'
            }}
          >
            Upload
          </button>
          <button
            onClick={() => setCurrentView('tags')}
            style={{
              padding: '8px 16px',
              cursor: 'pointer',
              backgroundColor: currentView === 'tags' ? '#007bff' : '#fff',
              color: currentView === 'tags' ? '#fff' : '#000',
              border: '1px solid #ddd',
              borderRadius: '4px'
            }}
          >
            Tags
          </button>
        </nav>
      </header>

      {/* Search Bar */}
      {currentView === 'gallery' && (
        <SearchBar onSearch={handleSearch} onClear={handleClearSearch} />
      )}

      {/* Main Content */}
      <main style={{ flex: 1, overflow: 'auto' }}>
        {currentView === 'gallery' ? (
          <MediaGallery searchFilters={searchFilters} />
        ) : currentView === 'upload' ? (
          <MediaUpload />
        ) : (
          <TagManager />
        )}
      </main>
    </div>
  );
}

export default App;
