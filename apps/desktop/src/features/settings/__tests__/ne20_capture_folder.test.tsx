import '@testing-library/jest-dom/vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import { CaptureFolderSetting } from '../StorageSection';
import { getSettings, pickFolder, saveSettings, type Settings } from '@/services/settings';

vi.mock('@/services/settings', () => ({ getSettings: vi.fn(), saveSettings: vi.fn(), pickFolder: vi.fn() }));
vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }));

afterEach(() => { cleanup(); vi.clearAllMocks(); });

const settings = (root: string) => ({ capture: { root }, effective_capture_root: root }) as unknown as Settings;
const DEFAULT = '/Users/photographer/Pictures/Session Manager/Capture';

it('NE20·C6(a) Settings → Storage shows the capture folder and Change… saves capture.root once', async () => {
  vi.mocked(getSettings).mockResolvedValue(settings(DEFAULT));
  vi.mocked(pickFolder).mockResolvedValue('/Volumes/Shots/Capture');
  vi.mocked(saveSettings).mockResolvedValue(settings('/Volumes/Shots/Capture'));
  render(<CaptureFolderSetting />);
  expect(screen.getByText('Takes effect the next time Session Manager starts.', { exact: false })).toBeInTheDocument();
  const path = screen.getByTestId('capture-folder-path');
  await waitFor(() => expect(path).toHaveTextContent(DEFAULT));
  fireEvent.click(screen.getByRole('button', { name: 'Change…' }));
  await waitFor(() => expect(path).toHaveTextContent('/Volumes/Shots/Capture'));
  expect(saveSettings).toHaveBeenCalledTimes(1);
  expect(saveSettings).toHaveBeenCalledWith({ capture: { root: '/Volumes/Shots/Capture' } });
  expect(screen.queryByRole('alert')).not.toBeInTheDocument();
});

it('NE20·C6(a) a folder inside the app data is refused with its sentence and nothing changes', async () => {
  vi.mocked(getSettings).mockResolvedValue(settings(DEFAULT));
  vi.mocked(pickFolder).mockResolvedValue('/Users/photographer/Library/Application Support/Session Manager/x');
  vi.mocked(saveSettings).mockRejectedValue(Object.assign(new Error("Choose a folder outside Session Manager's own data"),
    { code: 'capture_root_refused', data: {} }));
  render(<CaptureFolderSetting />);
  const path = screen.getByTestId('capture-folder-path');
  await waitFor(() => expect(path).toHaveTextContent(DEFAULT));
  fireEvent.click(screen.getByRole('button', { name: 'Change…' }));
  expect(await screen.findByRole('alert')).toHaveTextContent("Choose a folder outside Session Manager's own data");
  expect(saveSettings).toHaveBeenCalledTimes(1);
  expect(path).toHaveTextContent(DEFAULT);
});

it('NE20·C6(a) cancelling the picker saves nothing', async () => {
  vi.mocked(getSettings).mockResolvedValue(settings(DEFAULT));
  vi.mocked(pickFolder).mockResolvedValue(null);
  render(<CaptureFolderSetting />);
  await waitFor(() => expect(screen.getByTestId('capture-folder-path')).toHaveTextContent(DEFAULT));
  fireEvent.click(screen.getByRole('button', { name: 'Change…' }));
  await waitFor(() => expect(pickFolder).toHaveBeenCalledTimes(1));
  expect(saveSettings).not.toHaveBeenCalled();
});
