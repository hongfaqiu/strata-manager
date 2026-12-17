import type { AppLanguage } from "@strata-manager/core";
import { Download, LoaderCircle } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { ReleaseNotesMarkdown } from './ReleaseNotesMarkdown';
import { Dialog } from './components';
import { appUpdateSourceSummary, type AppUpdateState } from './appUpdateController';
import { localizedReleaseNotes, releaseNotes } from './updateReleaseNotes';
import './app-update-dialog.css';

export interface AppUpdateDialogProps {
  language: AppLanguage;
  state: AppUpdateState;
  idle?: boolean;
  onConfirm: (version: string) => Promise<void> | void;
  onClose: () => void;
}

/** Release metadata stays attached to the candidate the user is approving. */
export function AppUpdateDialog({ language, state, idle = true, onConfirm, onClose }: AppUpdateDialogProps) {
  const { t: translate } = useTranslation();
  const t = (key: string, values?: Record<string, unknown>) => String(translate(key, values as never));
  if (!state.version || state.phase === 'current' || state.phase === 'installed') return null;
  const version = state.version;
  const notes = localizedReleaseNotes(state.notes, language) ?? releaseNotes(state.notes);
  const busy = ['checking', 'downloading', 'installing'].includes(state.phase);
  // Closing only hides the dialog. The controller keeps the confirmed
  // download/installation running and the title bar badge reopens it.
  const close = () => onClose();
  const bytes = (value: number) => `${(value / 1024 ** 2).toFixed(1)} MiB`;
  const progress = t(state.total ? 'downloadBytes' : 'downloadBytesUnknown', { received: bytes(state.received), total: bytes(state.total ?? 0) });
  const errorText = t(state.errorStage === 'download' ? 'updateDownloadFailed' : state.errorStage === 'install' ? 'updateInstallFailed' : 'updateCheckFailed');
  const { source: sourceSummary, fallback: fallbackSummary } = appUpdateSourceSummary(state.source, state.fallbackChain, t);
  return <Dialog title={t('updateConfirmTitle', { version })} onClose={close}>
    <div className="app-update-dialog">
      <h3>{t('releaseNotesTitle')}</h3>
      <div className="app-update-release-notes" tabIndex={0} aria-label={t('releaseNotesTitle')}>
        {notes ? <ReleaseNotesMarkdown>{notes}</ReleaseNotesMarkdown> : <p>{t('releaseNotesMissing', { version })}</p>}
      </div>
      <p className="app-update-confirm-hint">{t('updateConfirmationHint')}</p>
      {sourceSummary && <p className="app-update-confirm-hint">{sourceSummary}</p>}
      {fallbackSummary && <p className="app-update-confirm-hint">{fallbackSummary}</p>}
      {!idle && !busy && <p className="notice" role="status">{t('updateWaitForIdle')}</p>}
      {state.error && <div className="notice error" role="alert"><span>{errorText}<details><summary>{t('updateErrorDetails')}</summary>{state.error}</details></span></div>}
      {busy && state.phase !== 'checking' && <p className="app-update-confirm-hint">{t('updateBackgroundHint')}</p>}
      {busy && <div className="app-update-progress" role="status" aria-live="polite"><LoaderCircle size={16} className="spin"/><span>{state.phase === 'downloading' ? `${t('downloadingAppUpdate')} · ${progress}` : state.phase === 'installing' ? t('installingAppUpdate') : t('checkingUpdates')}</span></div>}
      <div className="dialog-footer"><button type="button" onClick={close}>{busy ? t('updateContinueInBackground') : t('updateLater')}</button><button type="button" className="primary" disabled={busy || !idle} onClick={() => void onConfirm(version)}>{busy ? <LoaderCircle size={15} className="spin"/> : <Download size={15}/>} {state.downloaded ? t('installAppUpdate') : t('confirmAppUpdate')}</button></div>
    </div>
  </Dialog>;
}
