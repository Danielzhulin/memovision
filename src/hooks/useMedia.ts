import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import * as api from '../services/api';
import { MediaItem, Tag } from '../types';

// Query keys
export const mediaKeys = {
  all: ['media'] as const,
  lists: () => [...mediaKeys.all, 'list'] as const,
  list: (params?: { limit?: number; offset?: number }) =>
    [...mediaKeys.lists(), params] as const,
  details: () => [...mediaKeys.all, 'detail'] as const,
  detail: (id: number) => [...mediaKeys.details(), id] as const,
  search: (startDate: number, endDate: number) =>
    [...mediaKeys.all, 'search', startDate, endDate] as const,
};

/**
 * Hook to get all media items
 */
export function useMedia(
  params?: { limit?: number; offset?: number },
  enabled: boolean = true
) {
  return useQuery({
    queryKey: mediaKeys.list(params),
    queryFn: () => api.getAllMedia(params),
    enabled,
    placeholderData: enabled ? undefined : undefined, // Clear data when disabled
  });
}

/**
 * Hook to get a single media item
 */
export function useMediaDetail(id: number) {
  return useQuery({
    queryKey: mediaKeys.detail(id),
    queryFn: () => api.getMediaById(id),
    enabled: !!id,
  });
}

/**
 * Hook to search media by date range
 */
export function useMediaSearch(
  startDate: number,
  endDate: number,
  enabled: boolean = true
) {
  return useQuery({
    queryKey: mediaKeys.search(startDate, endDate),
    queryFn: () => api.searchMediaByDate(startDate, endDate),
    enabled: enabled && !!startDate && !!endDate,
  });
}

/**
 * Hook to upload media
 */
export function useUploadMedia() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (file: File) => api.uploadMedia(file),
    onSuccess: () => {
      // Invalidate and refetch media list
      queryClient.invalidateQueries({ queryKey: mediaKeys.lists() });
    },
  });
}

/**
 * Hook to delete media
 */
export function useDeleteMedia() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (id: number) => api.deleteMedia(id),
    onSuccess: () => {
      // Invalidate and refetch media list
      queryClient.invalidateQueries({ queryKey: mediaKeys.lists() });
    },
  });
}

/**
 * Hook to get tags for a media item
 */
export function useMediaTags(mediaId: number) {
  return useQuery({
    queryKey: [...mediaKeys.detail(mediaId), 'tags'] as const,
    queryFn: () => api.getTagsForMedia(mediaId),
    enabled: !!mediaId,
  });
}

/**
 * Hook to add a tag to a media item
 */
export function useAddTagToMedia() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ mediaId, tagId }: { mediaId: number; tagId: number }) =>
      api.addTagToMedia(mediaId, tagId),
    onSuccess: (_, variables) => {
      // Invalidate tags for this media item
      queryClient.invalidateQueries({
        queryKey: [...mediaKeys.detail(variables.mediaId), 'tags'],
      });
      // Also invalidate media lists
      queryClient.invalidateQueries({ queryKey: mediaKeys.lists() });
    },
  });
}

/**
 * Hook to remove a tag from a media item
 */
export function useRemoveTagFromMedia() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ mediaId, tagId }: { mediaId: number; tagId: number }) =>
      api.removeTagFromMedia(mediaId, tagId),
    onSuccess: (_, variables) => {
      // Invalidate tags for this media item
      queryClient.invalidateQueries({
        queryKey: [...mediaKeys.detail(variables.mediaId), 'tags'],
      });
      // Also invalidate media lists
      queryClient.invalidateQueries({ queryKey: mediaKeys.lists() });
    },
  });
}
