import { PageHeader } from '@/components/settings-kit';
import { EveningCard } from './EveningCard';
import { MethodsCard } from './MethodsCard';
import { RollerKindsCard } from './RollerKindsCard';
import { WidePlateCard } from './WidePlateCard';
import { STUDIO_TEXTS, refusalText, useStudio } from './useStudio';

/**
 * SC8 (book `10L` §Design "Settings › Studio set", SR17; `08E` kit rules): where the studio is set up, once — the set's
 * wide plate and its outline, the roller kinds and their calibration, the removal methods with the contact shadow, and
 * the Background card (Even background, the reference white). Every card reads the one studio answer (`qk.studio()`).
 */
export function StudioSetPage() {
  const { studio, error, sessionId } = useStudio();
  return <div className="sk-page">
    <PageHeader title={STUDIO_TEXTS.page} />
    <div className="sk-page-body">
      <p className="sk-page-lead">{STUDIO_TEXTS.lead}</p>
      {error && !studio && <p className="sk-page-alert" role="alert">{refusalText(error)}</p>}
      {studio && <>
        <WidePlateCard studio={studio} sessionId={sessionId} />
        <RollerKindsCard kinds={studio.roller_kinds} />
        <MethodsCard methods={studio.set.methods} />
        <EveningCard studio={studio} />
      </>}
    </div>
  </div>;
}
