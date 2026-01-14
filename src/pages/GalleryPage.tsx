import { useState } from 'react';
import { MediaGallery } from '../components/MediaGallery';
import { SearchBar, SearchFilters } from '../components/SearchBar';

export function GalleryPage() {
  const [searchFilters, setSearchFilters] = useState<SearchFilters | null>(null);

  const handleSearch = (filters: SearchFilters) => {
    setSearchFilters(filters);
  };

  const handleClearSearch = () => {
    setSearchFilters(null);
  };

  return (
    <div style={styles.container}>
      <SearchBar onSearch={handleSearch} onClear={handleClearSearch} />
      <MediaGallery searchFilters={searchFilters} />
    </div>
  );
}

const styles: Record<string, React.CSSProperties> = {
  container: {
    display: 'flex',
    flexDirection: 'column',
    height: '100%',
  },
};
