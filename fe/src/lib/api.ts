import type {
  Article,
  ArticlePayload,
  Course,
  CourseCategory,
  CoursePayload,
  LoginPayload,
  RegisterPayload,
  SavedResponse,
  User,
} from './types';

const API_BASE: string = import.meta.env.VITE_API_URL || '/api';

export class ApiError extends Error {
  status: number;

  constructor(message: string, status: number) {
    super(message);
    this.name = 'ApiError';
    this.status = status;
  }
}

async function request<T>(path: string, options: RequestInit = {}): Promise<T> {
  const res = await fetch(`${API_BASE}${path}`, {
    credentials: 'include',
    headers: {
      'Content-Type': 'application/json',
      ...options.headers,
    },
    ...options,
  });

  if (res.status === 204) {
    return null as T;
  }

  const data = (await res.json().catch(() => ({}))) as { error?: string };
  if (!res.ok) {
    throw new ApiError(data.error || `Request failed (${res.status})`, res.status);
  }
  return data as T;
}

export function fetchMe(): Promise<User> {
  return request<User>('/auth/me');
}

export function login(payload: LoginPayload): Promise<User> {
  return request<User>('/auth/login', {
    method: 'POST',
    body: JSON.stringify(payload),
  });
}

export function register(payload: RegisterPayload): Promise<User> {
  return request<User>('/auth/register', {
    method: 'POST',
    body: JSON.stringify(payload),
  });
}

export function logout(): Promise<{ message: string }> {
  return request<{ message: string }>('/auth/logout', {
    method: 'POST',
  });
}

export function fetchCourses(
  filters: { category?: CourseCategory | 'All'; q?: string } = {},
): Promise<Course[]> {
  const params = new URLSearchParams();
  if (filters.category && filters.category !== 'All') params.set('category', filters.category);
  if (filters.q?.trim()) params.set('q', filters.q.trim());
  const qs = params.toString();
  return request<Course[]>(`/courses${qs ? `?${qs}` : ''}`);
}

export function createCourse(payload: CoursePayload): Promise<Course> {
  return request<Course>('/courses', {
    method: 'POST',
    body: JSON.stringify(payload),
  });
}

export function updateCourse(id: number, payload: CoursePayload): Promise<Course> {
  return request<Course>(`/courses/${id}`, {
    method: 'PATCH',
    body: JSON.stringify(payload),
  });
}

export function deleteCourse(id: number): Promise<null> {
  return request<null>(`/courses/${id}`, {
    method: 'DELETE',
  });
}

export function fetchArticles(): Promise<Article[]> {
  return request<Article[]>('/articles');
}

export function fetchArticle(id: number): Promise<Article> {
  return request<Article>(`/articles/${id}`);
}

export function createArticle(payload: ArticlePayload): Promise<Article> {
  return request<Article>('/articles', {
    method: 'POST',
    body: JSON.stringify(payload),
  });
}

export function deleteArticle(id: number): Promise<null> {
  return request<null>(`/articles/${id}`, {
    method: 'DELETE',
  });
}

export function fetchSaved(): Promise<SavedResponse> {
  return request<SavedResponse>('/saved');
}

export function toggleSaved(
  item_type: 'article' | 'course',
  item_id: number,
): Promise<{ saved: boolean }> {
  return request<{ saved: boolean }>('/saved/toggle', {
    method: 'POST',
    body: JSON.stringify({ item_type, item_id }),
  });
}
