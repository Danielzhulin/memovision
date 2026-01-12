import React, { useState } from 'react';
import { useTags } from '../hooks/useTags';

export interface SearchFilters {
  startDate: string;
  endDate: string;
  selectedTags: number[];
  mediaType: 'all' | 'image' | 'video';
}

interface SearchBarProps {
  onSearch: (filters: SearchFilters) => void;
  onClear: () => void;
}

export const SearchBar: React.FC<SearchBarProps> = ({ onSearch, onClear }) => {
  const { data: tags } = useTags();
  const [startDate, setStartDate] = useState('');
  const [endDate, setEndDate] = useState('');
  const [selectedTags, setSelectedTags] = useState<number[]>([]);
  const [mediaType, setMediaType] = useState<'all' | 'image' | 'video'>('all');

  const handleSearch = () => {
    onSearch({
      startDate,
      endDate,
      selectedTags,
      mediaType,
    });
  };

  const handleClear = () => {
    setStartDate('');
    setEndDate('');
    setSelectedTags([]);
    setMediaType('all');
    onClear();
  };

  const toggleTag = (tagId: number) => {
    setSelectedTags((prev) =>
      prev.includes(tagId)
        ? prev.filter((id) => id !== tagId)
        : [...prev, tagId]
    );
  };

  const hasFilters = startDate || endDate || selectedTags.length > 0 || mediaType !== 'all';

  return (
    <div style={{ padding: '20px', backgroundColor: '#f5f5f5', borderRadius: '8px', marginBottom: '20px' }}>
      <h3 style={{ margin: '0 0 16px 0', fontSize: '18px' }}>Search & Filter</h3>

      <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '16px', marginBottom: '16px' }}>
        {/* Date Range */}
        <div>
          <label style={{ display: 'block', marginBottom: '8px', fontSize: '14px', fontWeight: 500 }}>
            Start Date
          </label>
          <input
            type="date"
            value={startDate}
            onChange={(e) => setStartDate(e.target.value)}
            style={{
              width: '100%',
              padding: '8px',
              fontSize: '14px',
              border: '1px solid #ddd',
              borderRadius: '4px',
            }}
          />
        </div>

        <div>
          <label style={{ display: 'block', marginBottom: '8px', fontSize: '14px', fontWeight: 500 }}>
            End Date
          </label>
          <input
            type="date"
            value={endDate}
            onChange={(e) => setEndDate(e.target.value)}
            style={{
              width: '100%',
              padding: '8px',
              fontSize: '14px',
              border: '1px solid #ddd',
              borderRadius: '4px',
            }}
          />
        </div>
      </div>

      {/* Media Type Filter */}
      <div style={{ marginBottom: '16px' }}>
        <label style={{ display: 'block', marginBottom: '8px', fontSize: '14px', fontWeight: 500 }}>
          Media Type
        </label>
        <div style={{ display: 'flex', gap: '8px' }}>
          {(['all', 'image', 'video'] as const).map((type) => (
            <button
              key={type}
              onClick={() => setMediaType(type)}
              style={{
                padding: '8px 16px',
                fontSize: '14px',
                backgroundColor: mediaType === type ? '#4CAF50' : 'white',
                color: mediaType === type ? 'white' : '#333',
                border: '1px solid #ddd',
                borderRadius: '4px',
                cursor: 'pointer',
                transition: 'all 0.2s ease',
              }}
            >
              {type.charAt(0).toUpperCase() + type.slice(1)}
            </button>
          ))}
        </div>
      </div>

      {/* Tags Filter */}
      {tags && tags.length > 0 && (
        <div style={{ marginBottom: '16px' }}>
          <label style={{ display: 'block', marginBottom: '8px', fontSize: '14px', fontWeight: 500 }}>
            Tags
          </label>
          <div style={{ display: 'flex', flexWrap: 'wrap', gap: '8px' }}>
            {tags.map((tag) => (
              <button
                key={tag.id}
                onClick={() => toggleTag(tag.id!)}
                style={{
                  padding: '6px 12px',
                  fontSize: '13px',
                  backgroundColor: selectedTags.includes(tag.id!)
                    ? '#2196F3'
                    : 'white',
                  color: selectedTags.includes(tag.id!) ? 'white' : '#333',
                  border: '1px solid #ddd',
                  borderRadius: '16px',
                  cursor: 'pointer',
                  transition: 'all 0.2s ease',
                }}
              >
                {tag.name}
                {selectedTags.includes(tag.id!) && ' ✓'}
              </button>
            ))}
          </div>
        </div>
      )}

      {/* Action Buttons */}
      <div style={{ display: 'flex', gap: '8px' }}>
        <button
          onClick={handleSearch}
          disabled={!hasFilters}
          style={{
            padding: '10px 24px',
            fontSize: '14px',
            backgroundColor: hasFilters ? '#4CAF50' : '#ccc',
            color: 'white',
            border: 'none',
            borderRadius: '4px',
            cursor: hasFilters ? 'pointer' : 'not-allowed',
            fontWeight: 500,
          }}
        >
          Search
        </button>

        {hasFilters && (
          <button
            onClick={handleClear}
            style={{
              padding: '10px 24px',
              fontSize: '14px',
              backgroundColor: 'white',
              color: '#333',
              border: '1px solid #ddd',
              borderRadius: '4px',
              cursor: 'pointer',
              fontWeight: 500,
            }}
          >
            Clear Filters
          </button>
        )}
      </div>
    </div>
  );
};
