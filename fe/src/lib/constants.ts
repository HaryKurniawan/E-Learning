import type { CourseCategory, CourseProgress, UserRole } from './types';

export const ROLE_LABELS: Record<UserRole, string> = {
  user: 'Pelajar',
  instructor: 'Pemateri',
  admin: 'Admin',
};

export const CATEGORIES: Array<CourseCategory | 'All'> = [
  'All',
  'Design',
  'Development',
  'Marketing',
  'Data',
];

export const PROGRESS_LABELS: Record<CourseProgress, string> = {
  not_started: 'Belum Mulai',
  in_progress: 'Sedang Belajar',
  completed: 'Selesai',
};

export function formatRelativeTime(iso: string): string {
  if (!iso) return '';
  const diffMs = Date.now() - new Date(iso).getTime();
  const mins = Math.floor(diffMs / 60000);
  if (mins < 1) return 'Baru saja';
  if (mins < 60) return `${mins}m lalu`;
  const hours = Math.floor(mins / 60);
  if (hours < 24) return `${hours}j lalu`;
  const days = Math.floor(hours / 24);
  return `${days} hari lalu`;
}

export function getInitials(name: string): string {
  return name
    .split(' ')
    .filter(Boolean)
    .slice(0, 2)
    .map((p) => p[0]?.toUpperCase() ?? '')
    .join('');
}
