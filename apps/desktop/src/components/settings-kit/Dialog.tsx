import type { ReactNode } from 'react';
import { Dialog as UiDialog, DialogContent, DialogTitle } from '@/components/ui/dialog';

/** The kit's dialog for creation flows (560 px, radius 14): `components/ui/dialog` restyled. The footer holds the
 *  actions (one `PrimaryButton` at most, KT.5); Esc closes it (VA-D18). */
export function Dialog({ open, onOpenChange, title, children, footer }: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  children?: ReactNode;
  footer?: ReactNode;
}) {
  return <UiDialog open={open} onOpenChange={onOpenChange}>
    <DialogContent className="sk-dialog" showCloseButton={false} aria-describedby={undefined}>
      <DialogTitle className="sk-dialog-title">{title}</DialogTitle>
      {children !== undefined && <div className="sk-dialog-body">{children}</div>}
      {footer !== undefined && <div className="sk-dialog-footer">{footer}</div>}
    </DialogContent>
  </UiDialog>;
}
