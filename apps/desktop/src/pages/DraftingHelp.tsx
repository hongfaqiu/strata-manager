import { CircleHelp } from 'lucide-react';

/**
 * A small ⓘ button that holds the long explanation of the drafting area. It reuses the app-wide `data-tooltip`
 * hint (TooltipLayer shows it on hover and on keyboard focus, Escape dismisses it) and the same icon-button
 * pattern as ApiVerificationPanel: `aria-label` names the button, `aria-description` carries the text for
 * assistive tech (TooltipLayer also adds `aria-describedby` while the hint is shown).
 */
export function DraftingHelp({ label, text, testId }: { label: string; text: string; testId?: string }) {
  return <button type="button" className="st-btn st-btn--icon startup-drafting-help" data-testid={testId} data-tooltip={text} aria-label={label} aria-description={text}><CircleHelp size={14}/></button>;
}
