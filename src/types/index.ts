// Media types
export interface MediaItem {
  id: number;
  filename: string;
  file_path: string;
  media_type: 'image' | 'video';
  file_size: number;
  created_at: number;
  imported_at: number;
  latitude?: number;
  longitude?: number;
  exif_data?: string;
  thumbnail_path?: string;
  width?: number;
  height?: number;
  duration?: number;
  user_id: number;
}

// Tag types
export interface Tag {
  id: number;
  name: string;
  created_at: number;
  user_id: number;
}

// Search filter types
export interface SearchFilter {
  dateStart?: number;
  dateEnd?: number;
  tags?: number[];
  mediaType?: 'image' | 'video' | 'all';
  location?: {
    latitude: number;
    longitude: number;
    radius: number;
  };
}
