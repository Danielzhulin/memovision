import React, { useState, useRef } from 'react';
import { useUploadMedia } from '../hooks/useMedia';
import { useToast } from './Toast';

export const MediaUpload: React.FC = () => {
  const [isDragging, setIsDragging] = useState(false);
  const fileInputRef = useRef<HTMLInputElement>(null);
  const uploadMutation = useUploadMedia();
  const { showToast, ToastContainer } = useToast();

  const handleDragOver = (e: React.DragEvent) => {
    e.preventDefault();
    setIsDragging(true);
  };

  const handleDragLeave = (e: React.DragEvent) => {
    e.preventDefault();
    setIsDragging(false);
  };

  const handleDrop = async (e: React.DragEvent) => {
    e.preventDefault();
    setIsDragging(false);

    const files = Array.from(e.dataTransfer.files);
    await handleFiles(files);
  };

  const handleFileSelect = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const files = e.target.files ? Array.from(e.target.files) : [];
    await handleFiles(files);
  };

  const handleFiles = async (files: File[]) => {
    if (files.length === 0) return;

    let successCount = 0;
    let errorCount = 0;

    for (const file of files) {
      try {
        await uploadMutation.mutateAsync(file);
        successCount++;
      } catch (error) {
        console.error('Upload failed:', error);
        errorCount++;
      }
    }

    if (errorCount === 0) {
      showToast(`Successfully uploaded ${successCount} file(s)!`, 'success');
    } else if (successCount > 0) {
      showToast(
        `Uploaded ${successCount} file(s), ${errorCount} failed.`,
        'error'
      );
    } else {
      showToast(`Failed to upload ${errorCount} file(s).`, 'error');
    }

    // Reset file input
    if (fileInputRef.current) {
      fileInputRef.current.value = '';
    }
  };

  const handleButtonClick = () => {
    fileInputRef.current?.click();
  };

  return (
    <div
      onDragOver={handleDragOver}
      onDragLeave={handleDragLeave}
      onDrop={handleDrop}
      style={{
        padding: '40px',
        border: `2px dashed ${isDragging ? '#4CAF50' : '#ccc'}`,
        borderRadius: '8px',
        textAlign: 'center',
        backgroundColor: isDragging ? '#f0f8f0' : 'white',
        transition: 'all 0.3s ease',
        cursor: 'pointer',
      }}
      onClick={handleButtonClick}
    >
      <h3 style={{ margin: '0 0 10px 0' }}>Media Upload</h3>
      <p style={{ color: '#666', margin: '0 0 20px 0' }}>
        Drag and drop images/videos here or click to browse
      </p>

      <input
        ref={fileInputRef}
        type="file"
        multiple
        accept="image/*,video/*"
        onChange={handleFileSelect}
        style={{ display: 'none' }}
      />

      <button
        onClick={(e) => {
          e.stopPropagation();
          handleButtonClick();
        }}
        disabled={uploadMutation.isPending}
        style={{
          padding: '10px 24px',
          fontSize: '14px',
          backgroundColor: uploadMutation.isPending ? '#ccc' : '#4CAF50',
          color: 'white',
          border: 'none',
          borderRadius: '4px',
          cursor: uploadMutation.isPending ? 'not-allowed' : 'pointer',
          transition: 'background-color 0.3s ease',
        }}
      >
        {uploadMutation.isPending ? 'Uploading...' : 'Select Files'}
      </button>

      <ToastContainer />
    </div>
  );
};
