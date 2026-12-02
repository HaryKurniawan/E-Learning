use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter,
    Set,
};

use crate::{
    auth::hash_password,
    entities::{
        article, course,
        user::{self, Entity as User},
    },
};

async fn ensure_user(
    db: &DatabaseConnection,
    name: &str,
    email: &str,
    role: &str,
    raw_password: &str,
) -> user::Model {
    if let Some(existing) = User::find()
        .filter(user::Column::Email.eq(email))
        .one(db)
        .await
        .expect("Failed to query seed user")
    {
        return existing;
    }

    let password_hash = hash_password(raw_password).expect("Failed to hash seed password");
    let new_user = user::ActiveModel {
        name: Set(name.to_string()),
        email: Set(email.to_string()),
        role: Set(role.to_string()),
        password_hash: Set(password_hash),
        created_at: Set(Utc::now()),
        ..Default::default()
    };

    new_user.insert(db).await.expect("Failed to insert seed user")
}

pub async fn run(db: &DatabaseConnection) {
    let _admin = ensure_user(db, "Admin LMS", "admin@lms.dev", "admin", "password123").await;
    let instructor = ensure_user(
        db,
        "Dina Pemateri",
        "mentor@lms.dev",
        "instructor",
        "password123",
    )
    .await;
    let _student = ensure_user(db, "Budi Pelajar", "user@lms.dev", "user", "password123").await;

    let course_count = course::Entity::find()
        .count(db)
        .await
        .expect("Failed to count courses");

    let now = Utc::now();
    if course_count == 0 {
        let samples = [
            (
                "Lead Product Design",
                "Dribbble",
                "Design",
                "Intermediate",
                "6h 20m",
                "in_progress",
                "Pelajari cara merancang produk digital dari riset pengguna, wireframe, hingga design system yang scalable.",
                "Riset Pengguna & Persona\nInformation Architecture\nDesign System & Komponen\nPrototyping Interaktif",
            ),
            (
                "Full Stack Rust & SvelteKit",
                "Google Dev",
                "Development",
                "Beginner",
                "8h 15m",
                "not_started",
                "Bangun aplikasi web modern menggunakan Axum, SeaORM, PostgreSQL, dan SvelteKit TypeScript.",
                "REST API dengan Axum\nORM & PostgreSQL dengan SeaORM\nAutentikasi JWT HttpOnly Cookies\nUI Mobile dengan SvelteKit & Tailwind",
            ),
            (
                "UI / UX Fundamentals",
                "Studio Lab",
                "Design",
                "Beginner",
                "4h 10m",
                "completed",
                "Dasar-dasar tipografi, hierarki visual, warna, dan tata letak untuk antarmuka mobile modern.",
                "Prinsip Hierarki Visual\nTipografi & Grid Mobile\nMicro-interaction",
            ),
            (
                "Digital Growth Marketing",
                "Growth Hub",
                "Marketing",
                "Intermediate",
                "5h 00m",
                "not_started",
                "Strategi akuisisi pengguna, funnel analytics, dan kampanye konten berbasis data.",
                "Menentukan Target Audiens\nContent Funnel & Copywriting\nAnalisis Konversi & Retensi",
            ),
        ];

        for (title, instructor_name, category, level, duration, progress, description, syllabus) in
            samples
        {
            let model = course::ActiveModel {
                user_id: Set(instructor.id),
                title: Set(title.to_string()),
                instructor: Set(instructor_name.to_string()),
                category: Set(category.to_string()),
                level: Set(level.to_string()),
                duration: Set(duration.to_string()),
                progress: Set(progress.to_string()),
                description: Set(description.to_string()),
                syllabus: Set(syllabus.to_string()),
                created_at: Set(now),
                updated_at: Set(now),
                ..Default::default()
            };
            model.insert(db).await.expect("Failed to insert seed course");
        }
    }

    let article_samples = [
        (
            "Membangun Design System untuk Aplikasi Mobile",
            "Design",
            "5 min read",
            "Design system membantu tim menjaga konsistensi warna, tipografi, radius kartu, serta interaksi antar halaman.\n\nMulailah dengan mendefinisikan token warna primary, permukaan netral, dan skala spasi 4px/8px sebelum membuat komponen UI.\n\nDengan komponen yang terstandarisasi, developer dan designer dapat berkolaborasi lebih cepat tanpa mengulang gaya CSS yang sama.",
        ),
        (
            "Kenapa Rust Cocok untuk Backend LMS Modern",
            "Development",
            "6 min read",
            "Dengan Axum dan SeaORM, Rust memberikan performa tinggi dan keamanan memori tanpa garbage collector.\n\nValidasi tipe data di compile-time membuat API lebih andal ketika aplikasi berkembang dan melayani ribuan permintaan secara bersamaan.\n\nDitambah manajemen koneksi asinkron Tokio ke PostgreSQL, latency endpoint tetap rendah dan stabil.",
        ),
        (
            "Tips Belajar Konsisten 30 Menit Setiap Hari",
            "Marketing",
            "4 min read",
            "Belajar sedikit demi sedikit secara konsisten jauh lebih efektif daripada maraton sesekali.\n\nGunakan metode active recall: setelah membaca materi 20 menit, luangkan 10 menit untuk merangkum dengan kata-kata sendiri atau langsung mempraktikkannya pada proyek kecil.",
        ),
        (
            "Membaca Metrik Retensi & Progres Siswa",
            "Data",
            "5 min read",
            "Data penyelesaian modul membantu pemateri mengetahui bagian mana yang paling sulit dipahami oleh pelajar.\n\nPerhatikan titik di mana banyak peserta berhenti (drop-off rate), lalu pecah materi tersebut menjadi langkah-langkah yang lebih ringkas dan interaktif.",
        ),
        (
            "Micro-Interaction yang Membuat UI Terasa Hidup",
            "Design",
            "4 min read",
            "Transisi halus pada tombol, sticky header yang tertimpa mulus saat di-scroll, dan feedback instan saat menyimpan item membuat aplikasi terasa premium.\n\nKuncinya adalah menjaga durasi animasi tetap singkat (150ms–250ms) agar responsif dan tidak mengganggu fokus pengguna.",
        ),
    ];

    for (title, category, read_time, content) in article_samples {
        let exists = article::Entity::find()
            .filter(article::Column::Title.eq(title))
            .one(db)
            .await
            .expect("Failed to check seed article");

        if exists.is_none() {
            let model = article::ActiveModel {
                user_id: Set(instructor.id),
                title: Set(title.to_string()),
                author: Set(instructor.name.clone()),
                category: Set(category.to_string()),
                read_time: Set(read_time.to_string()),
                content: Set(content.to_string()),
                created_at: Set(now),
                ..Default::default()
            };
            model.insert(db).await.expect("Failed to insert seed article");
        }
    }

    tracing::info!("Database seeded with roles (admin, instructor, user), courses, and articles");
}
