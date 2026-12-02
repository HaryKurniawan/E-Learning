# E-Learning

Monorepo aplikasi **E-Learning / LMS** dengan backend **Rust (Axum + SeaORM + PostgreSQL + JWT Cookies)** dan frontend **SvelteKit (TypeScript + Tailwind CSS)**.

## Struktur Proyek
- `be/` — Backend REST API Rust (Axum, SeaORM, PostgreSQL, Argon2, JWT HttpOnly Cookies, RBAC `admin` / `instructor` / `user`, dan seeder otomatis).
- `fe/` — Frontend SvelteKit TypeScript + Tailwind CSS (mobile-first UI dengan `/login`, `/register`, `/home`, `/articles`, `/articles/[id]`, `/courses`, `/saved`, `/profile`, `/pricing`).

## Cara Menjalankan

### 1. Backend (`be/`)
```powershell
cd be
copy .env.example .env
cargo run
```

### 2. Frontend (`fe/`)
```powershell
cd fe
npm install
npm run dev
```
