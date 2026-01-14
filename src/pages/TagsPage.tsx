import { TagManager } from '../components/TagManager';

export function TagsPage() {
  return (
    <div style={styles.container}>
      <TagManager />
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
