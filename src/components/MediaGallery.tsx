import React, { useState, useMemo } from 'react';
import { useMedia, useDeleteMedia, useMediaSearch, useMediaTags, useAddTagToMedia, useRemoveTagFromMedia } from '../hooks/useMedia';
import { useMediaByTag, useTags } from '../hooks/useTags';
import { getThumbnailUrl, getMediaUrl } from '../services/api';
import { MediaItem } from '../types';
import { SearchFilters } from './SearchBar';
import { useToast } from './Toast';

interface MediaGalleryProps {
  searchFilters: SearchFilters | null;
}

export const MediaGallery: React.FC<MediaGalleryProps> = ({ searchFilters }) => {
  const deleteMutation = useDeleteMedia();
  const [selectedMedia, setSelectedMedia] = useState<MediaItem | null>(null);
  const { data: allTags } = useTags();
  const { data: mediaTags } = useMediaTags(selectedMedia?.id || 0);
  const addTagMutation = useAddTagToMedia();
  const removeTagMutation = useRemoveTagFromMedia();
  const { showToast, ToastContainer } = useToast();

  // Keyboard shortcut: Escape to close modal
  React.useEffect(() => {
    const handleEscape = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && selectedMedia) {
        setSelectedMedia(null);
      }
    };
    window.addEventListener('keydown', handleEscape);
    return () => window.removeEventListener('keydown', handleEscape);
  }, [selectedMedia]);

  // Determine which query to use based on search filters
  const hasDateFilter = Boolean(searchFilters?.startDate && searchFilters?.endDate);
  const hasTagFilter = Boolean(searchFilters?.selectedTags && searchFilters.selectedTags.length > 0);

  // Fetch all media by default
  const { data: allMedia, isLoading: isLoadingAll, error: errorAll } = useMedia(
    undefined,
    !hasDateFilter && !hasTagFilter
  );

  // Fetch by date range if dates are provided
  const startTimestamp = searchFilters?.startDate
    ? Math.floor(new Date(searchFilters.startDate).getTime() / 1000)
    : 0;
  const endTimestamp = searchFilters?.endDate
    ? Math.floor(new Date(searchFilters.endDate + 'T23:59:59').getTime() / 1000)
    : 0;

  const { data: dateFilteredMedia, isLoading: isLoadingDate, error: errorDate } = useMediaSearch(
    startTimestamp,
    endTimestamp,
    hasDateFilter
  );

  // Fetch by tag if tags are selected (use first tag for now)
  const { data: tagFilteredMedia, isLoading: isLoadingTag, error: errorTag } = useMediaByTag(
    searchFilters?.selectedTags?.[0] || 0,
    hasTagFilter
  );

  // Combine the results and apply client-side filtering
  const mediaItems = useMemo(() => {
    let items: MediaItem[] = [];

    // IMPORTANT: Only use data from the enabled query
    if (hasDateFilter && !isLoadingDate) {
      items = dateFilteredMedia || [];
    } else if (hasTagFilter && !isLoadingTag) {
      items = tagFilteredMedia || [];
    } else if (!hasDateFilter && !hasTagFilter && !isLoadingAll) {
      items = allMedia || [];
    } else {
      // Still loading
      items = [];
    }

    // Apply media type filter
    if (searchFilters?.mediaType && searchFilters.mediaType !== 'all') {
      items = items.filter((item) => item.media_type === searchFilters.mediaType);
    }

    // Apply tag filter on top of date filter (if both are present)
    if (hasDateFilter && hasTagFilter && searchFilters?.selectedTags) {
      // For now, this is a simple client-side filter
      // In production, you'd want a backend endpoint that supports combined filters
      items = items.filter((item) => {
        // This is a placeholder - we'd need to fetch tags for each media item
        // For now, just return all items
        return true;
      });
    }

    return items;
  }, [allMedia, dateFilteredMedia, tagFilteredMedia, searchFilters, hasDateFilter, hasTagFilter, isLoadingAll, isLoadingDate, isLoadingTag]);

  const isLoading = isLoadingAll || isLoadingDate || isLoadingTag;
  const error = errorAll || errorDate || errorTag;

  const handleDelete = async (id: number, e: React.MouseEvent) => {
    e.stopPropagation();
    if (window.confirm('Are you sure you want to delete this media?')) {
      try {
        await deleteMutation.mutateAsync(id);
        showToast('Media deleted successfully!', 'success');
        if (selectedMedia?.id === id) {
          setSelectedMedia(null);
        }
      } catch (error) {
        console.error('Delete failed:', error);
        showToast('Failed to delete media. Please try again.', 'error');
      }
    }
  };

  const getImageUrl = (item: MediaItem) => {
    if (item.thumbnail_path) {
      return getThumbnailUrl(item.thumbnail_path);
    }
    return getMediaUrl(item.file_path);
  };

  if (isLoading) {
    const loadingMessage = hasTagFilter
      ? `Loading media with tag: ${searchFilters?.selectedTags.map(id => {
          const tag = allTags?.find(t => t.id === id);
          return tag?.name || id;
        }).join(', ')}...`
      : 'Loading media...';

    return (
      <div style={{ padding: '20px', textAlign: 'center' }}>
        <p>{loadingMessage}</p>
      </div>
    );
  }

  if (error) {
    return (
      <div style={{ padding: '20px', textAlign: 'center', color: '#c62828' }}>
        <p>Error loading media: {error.message}</p>
      </div>
    );
  }

  if (!mediaItems || mediaItems.length === 0) {
    const isFiltering = searchFilters && (
      searchFilters.startDate ||
      searchFilters.endDate ||
      searchFilters.selectedTags.length > 0 ||
      searchFilters.mediaType !== 'all'
    );

    return (
      <div style={{ padding: '20px', textAlign: 'center' }}>
        <p style={{ color: '#666' }}>
          {isFiltering
            ? 'No media found matching your filters. Try adjusting your search criteria.'
            : 'No media yet. Upload some files to get started!'}
        </p>
        {isFiltering && searchFilters.selectedTags.length > 0 && (
          <p style={{ color: '#999', fontSize: '14px', marginTop: '8px' }}>
            Searching for tags: {searchFilters.selectedTags.map(id => {
              const tag = allTags?.find(t => t.id === id);
              return tag?.name || id;
            }).join(', ')}
          </p>
        )}
      </div>
    );
  }

  return (
    <>
      <div style={{ padding: '20px' }}>
        <div style={{ marginBottom: '16px' }}>
          <h3 style={{ margin: '0 0 8px 0' }}>
            Media Gallery ({mediaItems.length} items)
          </h3>
          {searchFilters && (searchFilters.selectedTags.length > 0 || searchFilters.mediaType !== 'all' || searchFilters.startDate || searchFilters.endDate) && (
            <div style={{ fontSize: '14px', color: '#666' }}>
              <span>Active filters: </span>
              {searchFilters.selectedTags.length > 0 && (
                <span style={{ marginRight: '12px' }}>
                  🏷️ Tags: {searchFilters.selectedTags.map(id => {
                    const tag = allTags?.find(t => t.id === id);
                    return tag?.name || `#${id}`;
                  }).join(', ')}
                </span>
              )}
              {searchFilters.mediaType !== 'all' && (
                <span style={{ marginRight: '12px' }}>
                  📁 Type: {searchFilters.mediaType}
                </span>
              )}
              {(searchFilters.startDate || searchFilters.endDate) && (
                <span>
                  📅 Date: {searchFilters.startDate || '?'} to {searchFilters.endDate || '?'}
                </span>
              )}
            </div>
          )}
        </div>
        <div
          style={{
            display: 'grid',
            gridTemplateColumns: 'repeat(auto-fill, minmax(200px, 1fr))',
            gap: '16px',
          }}
        >
          {mediaItems.map((item) => (
            <div
              key={item.id}
              onClick={() => setSelectedMedia(item)}
              style={{
                position: 'relative',
                aspectRatio: '1',
                borderRadius: '8px',
                overflow: 'hidden',
                cursor: 'pointer',
                backgroundColor: '#f0f0f0',
                transition: 'transform 0.2s ease',
              }}
              onMouseEnter={(e) => {
                e.currentTarget.style.transform = 'scale(1.05)';
              }}
              onMouseLeave={(e) => {
                e.currentTarget.style.transform = 'scale(1)';
              }}
            >
              {item.media_type === 'image' ? (
                <img
                  src={getImageUrl(item)}
                  alt={item.filename}
                  loading="lazy"
                  style={{
                    width: '100%',
                    height: '100%',
                    objectFit: 'cover',
                  }}
                />
              ) : (
                <div
                  style={{
                    width: '100%',
                    height: '100%',
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'center',
                    backgroundColor: '#333',
                    color: 'white',
                  }}
                >
                  <span>🎥 Video</span>
                </div>
              )}
              <button
                onClick={(e) => handleDelete(item.id!, e)}
                disabled={deleteMutation.isPending}
                style={{
                  position: 'absolute',
                  top: '8px',
                  right: '8px',
                  padding: '4px 8px',
                  fontSize: '12px',
                  backgroundColor: 'rgba(244, 67, 54, 0.9)',
                  color: 'white',
                  border: 'none',
                  borderRadius: '4px',
                  cursor: 'pointer',
                }}
              >
                Delete
              </button>
            </div>
          ))}
        </div>
      </div>

      {/* Media Detail Modal */}
      {selectedMedia && (
        <div
          onClick={() => setSelectedMedia(null)}
          style={{
            position: 'fixed',
            top: 0,
            left: 0,
            right: 0,
            bottom: 0,
            backgroundColor: 'rgba(0, 0, 0, 0.8)',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            zIndex: 1000,
            padding: '20px',
          }}
        >
          <div
            onClick={(e) => e.stopPropagation()}
            style={{
              backgroundColor: 'white',
              borderRadius: '8px',
              maxWidth: '900px',
              maxHeight: '90vh',
              overflow: 'auto',
              display: 'flex',
              flexDirection: 'column',
            }}
          >
            <div style={{ padding: '20px' }}>
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '16px' }}>
                <h3 style={{ margin: 0 }}>{selectedMedia.filename}</h3>
                <button
                  onClick={() => setSelectedMedia(null)}
                  style={{
                    padding: '8px 16px',
                    backgroundColor: '#f0f0f0',
                    border: 'none',
                    borderRadius: '4px',
                    cursor: 'pointer',
                  }}
                >
                  Close
                </button>
              </div>

              {selectedMedia.media_type === 'image' ? (
                <img
                  src={getMediaUrl(selectedMedia.file_path)}
                  alt={selectedMedia.filename}
                  style={{
                    maxWidth: '100%',
                    maxHeight: '60vh',
                    objectFit: 'contain',
                    borderRadius: '4px',
                  }}
                />
              ) : (
                <video
                  src={getMediaUrl(selectedMedia.file_path)}
                  controls
                  style={{
                    maxWidth: '100%',
                    maxHeight: '60vh',
                    borderRadius: '4px',
                  }}
                />
              )}

              <div style={{ marginTop: '20px', fontSize: '14px', color: '#666' }}>
                <p><strong>Type:</strong> {selectedMedia.media_type}</p>
                <p><strong>Size:</strong> {(selectedMedia.file_size / 1024 / 1024).toFixed(2)} MB</p>
                <p><strong>Uploaded:</strong> {new Date(selectedMedia.imported_at * 1000).toLocaleString()}</p>
                {selectedMedia.created_at && (
                  <p><strong>Created:</strong> {new Date(selectedMedia.created_at * 1000).toLocaleString()}</p>
                )}
                {selectedMedia.width && selectedMedia.height && (
                  <p><strong>Dimensions:</strong> {selectedMedia.width} x {selectedMedia.height}</p>
                )}
                {selectedMedia.latitude && selectedMedia.longitude && (
                  <p><strong>Location:</strong> {selectedMedia.latitude.toFixed(6)}, {selectedMedia.longitude.toFixed(6)}</p>
                )}
              </div>

              {/* Tag Management */}
              <div style={{ marginTop: '24px', borderTop: '1px solid #eee', paddingTop: '20px' }}>
                <h4 style={{ margin: '0 0 12px 0', fontSize: '16px' }}>Tags</h4>

                {/* Current Tags */}
                <div style={{ marginBottom: '16px' }}>
                  {mediaTags && mediaTags.length > 0 ? (
                    <div style={{ display: 'flex', flexWrap: 'wrap', gap: '8px' }}>
                      {mediaTags.map((tag) => (
                        <span
                          key={tag.id}
                          style={{
                            display: 'inline-flex',
                            alignItems: 'center',
                            gap: '6px',
                            padding: '4px 12px',
                            backgroundColor: '#2196F3',
                            color: 'white',
                            borderRadius: '16px',
                            fontSize: '13px',
                          }}
                        >
                          {tag.name}
                          <button
                            onClick={async () => {
                              if (selectedMedia.id && tag.id) {
                                try {
                                  await removeTagMutation.mutateAsync({
                                    mediaId: selectedMedia.id,
                                    tagId: tag.id,
                                  });
                                  showToast(`Tag "${tag.name}" removed!`, 'success');
                                } catch (error) {
                                  console.error('Failed to remove tag:', error);
                                  showToast('Failed to remove tag. Please try again.', 'error');
                                }
                              }
                            }}
                            style={{
                              background: 'none',
                              border: 'none',
                              color: 'white',
                              cursor: 'pointer',
                              padding: '0',
                              fontSize: '16px',
                              lineHeight: '1',
                            }}
                          >
                            ×
                          </button>
                        </span>
                      ))}
                    </div>
                  ) : (
                    <p style={{ color: '#999', fontSize: '13px', margin: 0 }}>
                      No tags assigned
                    </p>
                  )}
                </div>

                {/* Add Tag */}
                {allTags && allTags.length > 0 && (
                  <div>
                    <label style={{ display: 'block', marginBottom: '8px', fontSize: '14px', fontWeight: 500 }}>
                      Add Tag:
                    </label>
                    <div style={{ display: 'flex', flexWrap: 'wrap', gap: '8px' }}>
                      {allTags
                        .filter((tag) => !mediaTags?.find((mt) => mt.id === tag.id))
                        .map((tag) => (
                          <button
                            key={tag.id}
                            onClick={async () => {
                              if (selectedMedia.id && tag.id) {
                                try {
                                  await addTagMutation.mutateAsync({
                                    mediaId: selectedMedia.id,
                                    tagId: tag.id,
                                  });
                                  showToast(`Tag "${tag.name}" added!`, 'success');
                                } catch (error) {
                                  console.error('Failed to add tag:', error);
                                  showToast('Failed to add tag. Please try again.', 'error');
                                }
                              }
                            }}
                            disabled={addTagMutation.isPending}
                            style={{
                              padding: '4px 12px',
                              backgroundColor: 'white',
                              color: '#333',
                              border: '1px solid #ddd',
                              borderRadius: '16px',
                              cursor: 'pointer',
                              fontSize: '13px',
                            }}
                          >
                            + {tag.name}
                          </button>
                        ))}
                    </div>
                  </div>
                )}
              </div>
            </div>
          </div>
        </div>
      )}
      <ToastContainer />
    </>
  );
};
