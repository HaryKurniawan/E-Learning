export type CourseCategory = 'Design' | 'Development' | 'Marketing' | 'Data';
export type CourseLevel = 'Beginner' | 'Intermediate' | 'Advanced';
export type CourseProgress = 'not_started' | 'in_progress' | 'completed';
export type UserRole = 'user' | 'instructor' | 'admin';

export interface User {
  id: number;
  name: string;
  email: string;
  role: UserRole;
}

export interface Course {
  id: number;
  user_id: number;
  title: string;
  instructor: string;
  category: CourseCategory;
  level: CourseLevel;
  duration: string;
  description: string;
  syllabus: string;
  progress: CourseProgress;
  created_at: string;
  updated_at: string;
}

export interface CoursePayload {
  title?: string;
  instructor?: string;
  category?: CourseCategory;
  level?: CourseLevel;
  duration?: string;
  description?: string;
  syllabus?: string;
  progress?: CourseProgress;
}

export interface LoginPayload {
  email: string;
  password: string;
}

export interface RegisterPayload {
  name: string;
  email: string;
  password: string;
  role?: 'user' | 'instructor';
}

export interface Article {
  id: number;
  user_id: number;
  title: string;
  author: string;
  category: string;
  read_time: string;
  content: string;
  created_at: string;
  is_saved: boolean;
}

export interface ArticlePayload {
  title: string;
  category?: string;
  read_time?: string;
  content: string;
}

export interface SavedResponse {
  articles: Article[];
  courses: Course[];
}
