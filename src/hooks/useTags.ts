import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import * as api from '../services/api';

// Query keys
export const tagKeys = {
  all: ['tags'] as const,
  lists: () => [...tagKeys.all, 'list'] as const,
  details: () => [...tagKeys.all, 'detail'] as const,
  detail: (id: number) => [...tagKeys.details(), id] as const,
  media: (tagId: number) => [...tagKeys.all, 'media', tagId] as const,
};

/**
 * Hook to get all tags
 */
export function useTags() {
  return useQuery({
    queryKey: tagKeys.lists(),
    queryFn: () => api.getAllTags(),
  });
}

/**
 * Hook to get a single tag
 */
export function useTag(id: number) {
  return useQuery({
    queryKey: tagKeys.detail(id),
    queryFn: () => api.getTagById(id),
    enabled: !!id,
  });
}

/**
 * Hook to get media by tag
 */
export function useMediaByTag(tagId: number, enabled: boolean = true) {
  return useQuery({
    queryKey: tagKeys.media(tagId),
    queryFn: () => api.getMediaByTag(tagId),
    enabled: enabled && !!tagId,
    staleTime: 0, // Don't use stale data for tag searches
    placeholderData: undefined, // Don't keep previous data while loading
  });
}

/**
 * Hook to create a tag
 */
export function useCreateTag() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (name: string) => api.createTag(name),
    onSuccess: () => {
      // Invalidate and refetch tags list
      queryClient.invalidateQueries({ queryKey: tagKeys.lists() });
    },
  });
}

/**
 * Hook to delete a tag
 */
export function useDeleteTag() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (id: number) => api.deleteTag(id),
    onSuccess: () => {
      // Invalidate and refetch tags list
      queryClient.invalidateQueries({ queryKey: tagKeys.lists() });
    },
  });
}
