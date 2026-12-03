export type Locale = 'pt_BR' | 'en' | 'es' | 'fr' | 'de';

export type Section = 'projects' | 'articles' | 'news' | 'blog' | 'links';

export interface Project {
    id: number;
    slug: string;
    name: string;
    repo: string | null;
    category: string;
    title: Record<string, string> | null;
    content: Record<string, string> | null;
    language: string | null;
    topics: string[] | null;
    versions: string[] | null;
    stars: number;
    downloads: number;
    downloads_label: string | null;
    license: string | null;
    github_url: string | null;
    packagist_url: string | null;
    npm_url: string | null;
    docs_url: string | null;
    demo_url: string | null;
    featured: boolean;
    mine: boolean;
    indexable: boolean;
    published_at: string | null;
}

export interface Category {
    value: string;
    labels: Record<string, string> | null;
    count: number;
}

export interface StackItem {
    group: string;
    name: string;
    version: string | null;
    packagist: string | null;
    slug: string | null;
    author: boolean;
    description: Record<string, string> | null;
}

export interface SiteStats {
    repos: number;
    public_sponsors: number;
    contributions: { cells: number[]; total: number };
    cards: { label_key: string; target: number; suffix?: string; decimals?: number }[];
}

export interface Paginator<T> {
    data: T[];
    current_page: number;
    last_page: number;
    total: number;
    prev_page_url: string | null;
    next_page_url: string | null;
}

export interface SharedProps {
    locale: Locale;
    locales: Locale[];
    mainUrl: string;
    stack: 'go' | 'rust';
    [key: string]: unknown;
}
