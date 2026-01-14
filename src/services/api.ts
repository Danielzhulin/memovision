import axios from 'axios';
import { MediaItem, Tag } from '../types';
import { AuthResponse, LoginRequest, RegisterRequest, User } from '../types/auth';

// API base URL - defaults to localhost:3000 for development
const API_BASE_URL = import.meta.env.VITE_API_URL || 'http://localhost:3000';

const api = axios.create({
  baseURL: API_BASE_URL,
  headers: {
    'Content-Type': 'application/json',
  },
});

// Add request interceptor to attach token to all requests
api.interceptors.request.use(
  (config) => {
    const token = localStorage.getItem('auth_token');
    if (token) {
      config.headers.Authorization = `Bearer ${token}`;
    }
    return config;
  },
  (error) => {
    return Promise.reject(error);
  }
);

// Add response interceptor to handle 401 errors
api.interceptors.response.use(
  (response) => response,
  (error) => {
    if (error.response?.status === 401) {
      // Token invalid/expired - clear auth and redirect to login
      localStorage.removeItem('auth_token');
      localStorage.removeItem('auth_user');
      window.location.href = '/login';
    }
    return Promise.reject(error);
  }
);

// ===== Authentication API =====

/**
 * Register a new user
 */
export async function register(data: RegisterRequest): Promise<AuthResponse> {
  const response = await api.post<AuthResponse>('/api/auth/register', data);
  return response.data;
}

/**
 * Login a user
 */
export async function login(data: LoginRequest): Promise<AuthResponse> {
  const response = await api.post<AuthResponse>('/api/auth/login', data);
  return response.data;
}

/**
 * Get current user information
 */
export async function getCurrentUser(): Promise<User> {
  const response = await api.get<User>('/api/auth/me');
  return response.data;
}

// ===== Media API =====

/**
 * Upload a media file
 */
export async function uploadMedia(file: File): Promise<MediaItem> {
  const formData = new FormData();
  formData.append('file', file);

  // Remove the default Content-Type header and let axios set multipart/form-data with boundary
  const response = await api.post<MediaItem>('/api/upload', formData, {
    headers: {
      'Content-Type': undefined,
    },
  });

  return response.data;
}

/**
 * Get all media items with optional pagination
 */
export async function getAllMedia(params?: {
  limit?: number;
  offset?: number;
}): Promise<MediaItem[]> {
  const response = await api.get<MediaItem[]>('/api/media', { params });
  return response.data;
}

/**
 * Get a single media item by ID
 */
export async function getMediaById(id: number): Promise<MediaItem> {
  const response = await api.get<MediaItem>(`/api/media/${id}`);
  return response.data;
}

/**
 * Delete a media item
 */
export async function deleteMedia(id: number): Promise<void> {
  await api.delete(`/api/media/${id}`);
}

/**
 * Search media by date range
 */
export async function searchMediaByDate(
  startDate: number,
  endDate: number
): Promise<MediaItem[]> {
  const response = await api.get<MediaItem[]>('/api/media/search/date', {
    params: {
      start_date: startDate,
      end_date: endDate,
    },
  });
  return response.data;
}

// ===== Tags API =====

/**
 * Get all tags
 */
export async function getAllTags(): Promise<Tag[]> {
  const response = await api.get<Tag[]>('/api/tags');
  return response.data;
}

/**
 * Get a single tag by ID
 */
export async function getTagById(id: number): Promise<Tag> {
  const response = await api.get<Tag>(`/api/tags/${id}`);
  return response.data;
}

/**
 * Create a new tag
 */
export async function createTag(name: string): Promise<Tag> {
  const response = await api.post<Tag>('/api/tags', {
    name,
    created_at: Math.floor(Date.now() / 1000),
  });
  return response.data;
}

/**
 * Delete a tag
 */
export async function deleteTag(id: number): Promise<void> {
  await api.delete(`/api/tags/${id}`);
}

/**
 * Get all media items with a specific tag
 */
export async function getMediaByTag(tagId: number): Promise<MediaItem[]> {
  const response = await api.get<MediaItem[]>(`/api/tags/${tagId}/media`);
  return response.data;
}

// ===== Tag Assignment Operations =====

/**
 * Add a tag to a media item
 */
export async function addTagToMedia(mediaId: number, tagId: number): Promise<void> {
  await api.post(`/api/media/${mediaId}/tags/${tagId}`);
}

/**
 * Remove a tag from a media item
 */
export async function removeTagFromMedia(mediaId: number, tagId: number): Promise<void> {
  await api.delete(`/api/media/${mediaId}/tags/${tagId}`);
}

/**
 * Get all tags for a media item
 */
export async function getTagsForMedia(mediaId: number): Promise<Tag[]> {
  const response = await api.get<Tag[]>(`/api/media/${mediaId}/tags`);
  return response.data;
}

// ===== Health Check =====

/**
 * Check if the API is healthy
 */
export async function healthCheck(): Promise<{ service: string; status: string }> {
  const response = await api.get<{ service: string; status: string }>('/health');
  return response.data;
}

// ===== Media File URLs =====

/**
 * Get the full URL for a media file
 */
export function getMediaUrl(filePath: string): string {
  return `${API_BASE_URL}/media/${filePath}`;
}

/**
 * Get the full URL for a thumbnail
 */
export function getThumbnailUrl(thumbnailPath: string): string {
  return `${API_BASE_URL}/media/${thumbnailPath}`;
}
