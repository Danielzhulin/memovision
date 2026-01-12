import React, { useState } from 'react';
import { useTags, useCreateTag, useDeleteTag } from '../hooks/useTags';
import { useToast } from './Toast';

export const TagManager: React.FC = () => {
  const { data: tags, isLoading } = useTags();
  const createMutation = useCreateTag();
  const deleteMutation = useDeleteTag();
  const [newTagName, setNewTagName] = useState('');
  const [showCreateForm, setShowCreateForm] = useState(false);
  const { showToast, ToastContainer } = useToast();

  const handleCreateTag = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newTagName.trim()) return;

    try {
      await createMutation.mutateAsync(newTagName.trim());
      showToast(`Tag "${newTagName.trim()}" created successfully!`, 'success');
      setNewTagName('');
      setShowCreateForm(false);
    } catch (error) {
      console.error('Failed to create tag:', error);
      showToast('Failed to create tag. Please try again.', 'error');
    }
  };

  const handleDeleteTag = async (id: number, name: string) => {
    if (window.confirm(`Delete tag "${name}"? This will remove it from all media items.`)) {
      try {
        await deleteMutation.mutateAsync(id);
        showToast(`Tag "${name}" deleted successfully!`, 'success');
      } catch (error) {
        console.error('Failed to delete tag:', error);
        showToast('Failed to delete tag. Please try again.', 'error');
      }
    }
  };

  if (isLoading) {
    return <div style={{ padding: '20px' }}>Loading tags...</div>;
  }

  return (
    <>
      <div style={{ padding: '20px' }}>
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '20px' }}>
          <h2 style={{ margin: 0 }}>Tag Management</h2>
        <button
          onClick={() => setShowCreateForm(!showCreateForm)}
          style={{
            padding: '8px 16px',
            backgroundColor: '#4CAF50',
            color: 'white',
            border: 'none',
            borderRadius: '4px',
            cursor: 'pointer',
            fontSize: '14px',
          }}
        >
          {showCreateForm ? 'Cancel' : '+ New Tag'}
        </button>
      </div>

      {showCreateForm && (
        <form
          onSubmit={handleCreateTag}
          style={{
            padding: '20px',
            backgroundColor: '#f5f5f5',
            borderRadius: '8px',
            marginBottom: '20px',
          }}
        >
          <div style={{ marginBottom: '12px' }}>
            <label style={{ display: 'block', marginBottom: '8px', fontSize: '14px', fontWeight: 500 }}>
              Tag Name
            </label>
            <input
              type="text"
              value={newTagName}
              onChange={(e) => setNewTagName(e.target.value)}
              placeholder="Enter tag name..."
              autoFocus
              style={{
                width: '100%',
                padding: '8px',
                fontSize: '14px',
                border: '1px solid #ddd',
                borderRadius: '4px',
              }}
            />
          </div>
          <div style={{ display: 'flex', gap: '8px' }}>
            <button
              type="submit"
              disabled={!newTagName.trim() || createMutation.isPending}
              style={{
                padding: '8px 16px',
                backgroundColor: newTagName.trim() ? '#4CAF50' : '#ccc',
                color: 'white',
                border: 'none',
                borderRadius: '4px',
                cursor: newTagName.trim() ? 'pointer' : 'not-allowed',
                fontSize: '14px',
              }}
            >
              {createMutation.isPending ? 'Creating...' : 'Create Tag'}
            </button>
            <button
              type="button"
              onClick={() => {
                setShowCreateForm(false);
                setNewTagName('');
              }}
              style={{
                padding: '8px 16px',
                backgroundColor: 'white',
                color: '#333',
                border: '1px solid #ddd',
                borderRadius: '4px',
                cursor: 'pointer',
                fontSize: '14px',
              }}
            >
              Cancel
            </button>
          </div>
        </form>
      )}

      <div style={{ backgroundColor: 'white', borderRadius: '8px', border: '1px solid #ddd' }}>
        {!tags || tags.length === 0 ? (
          <div style={{ padding: '40px', textAlign: 'center', color: '#666' }}>
            <p>No tags yet. Create your first tag to get started!</p>
          </div>
        ) : (
          <table style={{ width: '100%', borderCollapse: 'collapse' }}>
            <thead>
              <tr style={{ borderBottom: '2px solid #ddd' }}>
                <th style={{ padding: '12px', textAlign: 'left', fontSize: '14px', fontWeight: 600 }}>
                  Tag Name
                </th>
                <th style={{ padding: '12px', textAlign: 'left', fontSize: '14px', fontWeight: 600 }}>
                  Created
                </th>
                <th style={{ padding: '12px', textAlign: 'right', fontSize: '14px', fontWeight: 600 }}>
                  Actions
                </th>
              </tr>
            </thead>
            <tbody>
              {tags.map((tag) => (
                <tr key={tag.id} style={{ borderBottom: '1px solid #eee' }}>
                  <td style={{ padding: '12px' }}>
                    <span
                      style={{
                        display: 'inline-block',
                        padding: '4px 12px',
                        backgroundColor: '#2196F3',
                        color: 'white',
                        borderRadius: '16px',
                        fontSize: '13px',
                      }}
                    >
                      {tag.name}
                    </span>
                  </td>
                  <td style={{ padding: '12px', fontSize: '14px', color: '#666' }}>
                    {new Date(tag.created_at * 1000).toLocaleDateString()}
                  </td>
                  <td style={{ padding: '12px', textAlign: 'right' }}>
                    <button
                      onClick={() => handleDeleteTag(tag.id!, tag.name)}
                      disabled={deleteMutation.isPending}
                      style={{
                        padding: '6px 12px',
                        backgroundColor: '#f44336',
                        color: 'white',
                        border: 'none',
                        borderRadius: '4px',
                        cursor: 'pointer',
                        fontSize: '13px',
                      }}
                    >
                      Delete
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
      </div>
      <ToastContainer />
    </>
  );
};
