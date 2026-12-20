import { useEffect, useState } from 'react';
import { ActionButton } from '@/components/ui/action-button';
import { SkeletonRows } from '@/components/pending/SkeletonRows';
import { Skeleton } from '@/components/ui/skeleton';
import { qk, reads, useWindowQuery, writeChanged } from '@/lib/query';
import { PageHeader } from '@/features/shell/PageHeader';
import { ConversationsButton } from '@/features/conversations/ConversationsButton';
import { cameraFilesNotReceivedDismiss, cameraTakeBack } from '@/services/camera';
import { HelperLog } from './HelperLog';
import { toast } from 'sonner';
import { takeBackError, useTakeBackBlocked } from '@/features/shell/CameraCard';

const names: Record<string, string> = {
  data_dir: 'Data directory', hooks_compiled: 'Capture One hooks', nudge_listening: 'Event listener',
  document: 'Capture One document', document_not_open: 'Capture One document', document_not_session: 'Capture One document',
  document_not_created: 'Capture One document', document_not_front: 'Capture One document',
  editor_not_installed: 'Capture One', editor_not_pro: 'Capture One', editor_automation_denied: 'Capture One', editor_not_running: 'Capture One', style_not_found: 'Style',
  hooks: 'Installed hooks', hooks_not_installed: 'Installed hooks', recipes: 'Recipes', recipe_missing: 'Recipe missing',
  capture_folder_not_set: 'Capture folder', camera: 'Camera', camera_disconnected: 'Camera',
  camera_connecting: 'Camera', camera_busy: 'Camera', camera_auth_refused: 'Camera',
  camera_fingerprint_mismatch: 'Camera', camera_fingerprint_unconfirmed: 'Camera', camera_address_changed: 'Camera',
  camera_phone_connected: 'Camera', camera_held: 'Camera', camera_store_destination_unverified: 'Camera',
  camera_files_not_received: 'Camera', camera_ftp_unreachable: 'Camera', camera_photo_session_uncertain: 'Camera',
  camera_support_not_installed: 'Camera support', camera_sidecar_unavailable: 'Camera helper',
  editor_not_following: 'Capture One follows',
  integration_token_invalid: 'Shopify token', condition_field_missing: 'Condition photos field',
  preview_not_rendered: 'Previews', disk_space_low: 'Disk space', file_missing: 'Deleted files',
  retention_not_cleared: 'Storage clean-up',
  work_completions_held: 'Manager completions',
  // MT2 (MC-MT5): the measuring tape's entry (set while it needs action).
  tape: 'Measuring tape',
  // NE2 (MC-ND11 §2, 10K NS1): the native develop engine's entries.
  engine: 'Photo engine',
  macos_update: 'macOS update',
  derived: 'Rebuilt files',
};

export function HealthPage() {
  // CR30 (QC2, KS2): Health shows its kept answer at once and reads again at each open; the paths are kept.
  const report = useWindowQuery(reads.health());
  const health = report.data;
  const paths = useWindowQuery(reads.appPaths()).data;
  const loading = report.isPending;
  const error = report.error;
  const reload = () => writeChanged(qk.health());
  const [checkedAt, setCheckedAt] = useState<string | null>(null);
  useEffect(() => { if (report.dataUpdatedAt) setCheckedAt(new Date(report.dataUpdatedAt).toLocaleTimeString()); }, [report.dataUpdatedAt]);
  const hasHeldCamera = health?.items.some(item => item.code === 'camera_held') ?? false;
  // CR30 (QC2): the take-back key, shared with the header's camera card.
  const takeBackBlocked = useTakeBackBlocked(hasHeldCamera);
  const refresh = async () => { await reload(); };
  const takeBack = async () => { try { const result = await cameraTakeBack(); toast.success(result.camera_held ? 'Camera back on the cable' : 'Capture One reopened; the camera is still held'); await reload(); } catch (e) { toast.error(takeBackError(e)); } };

  return <><PageHeader title={<h1 className="health-title">Health</h1>} escapeGoesBack><ConversationsButton /><ActionButton variant="outline" action={refresh}>Retry checks</ActionButton></PageHeader><main className="health-shell">
    <section className="health-section" aria-label="System status"><h2>System status</h2>
      {loading ? <SkeletonRows n={4} /> : error ? <p role="alert">{String(error)}</p> : <div className="health-list">{health?.items.map((item, index) => <div className="health-row" key={`${item.code}-${index}`} data-ok={item.ok}>
        <div className="health-label"><span className="health-dot" data-ok={item.ok} />{names[item.code] ?? item.code}</div><div className="health-detail">{item.detail}{item.code.startsWith('document') && checkedAt && <span className="health-checked"> · checked {checkedAt}</span>}</div>
        {item.code === 'camera_files_not_received' && <ActionButton variant="outline" action={async () => { await cameraFilesNotReceivedDismiss(); await reload(); }}>Dismiss</ActionButton>}
        {item.code === 'camera_held' && <><ActionButton variant="outline" action={takeBack} disabled={takeBackBlocked !== null}>Take the camera back</ActionButton>{takeBackBlocked && <span>{takeBackBlocked}</span>}</>}
      </div>)}</div>}
      <HelperLog />
    </section>
    <section className="health-section" aria-label="Files"><h2>Files</h2><div className="health-list"><div className="health-row"><div className="health-label">Application data</div><div className="health-detail">{paths?.data_dir ?? <Skeleton className="h-4 w-48" />}</div></div></div></section>
  </main></>;
}

