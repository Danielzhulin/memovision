import { MediaUpload } from '../components/MediaUpload';

export function UploadPage() {
  return (
    <div style={styles.container}>
      <MediaUpload />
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
