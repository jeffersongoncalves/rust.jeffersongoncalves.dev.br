<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { reactive, watch } from 'vue';
import Layout from '../../components/Layout.vue';
import ProjectCard from '../../components/ProjectCard.vue';
import { useI18n } from '../../i18n';
import type { Category, Paginator, Project } from '../../types';

interface Filters {
    search: string;
    cat: string;
    source: 'own' | 'all';
    sort: 'stars' | 'downloads' | 'name';
    topic: string;
}

const props = defineProps<{ projects: Paginator<Project>; filters: Filters; categories: Category[] }>();

const { t, url, categoryLabel } = useI18n();
const form = reactive<Filters>({ ...props.filters });

let timer: ReturnType<typeof setTimeout> | undefined;

function apply() {
    const query = Object.fromEntries(Object.entries(form).filter(([, value]) => value !== ''));
    router.get(url('/projects'), query, { preserveState: true, preserveScroll: true, replace: true });
}

watch(
    () => form.search,
    () => {
        clearTimeout(timer);
        timer = setTimeout(apply, 300);
    },
);
watch(() => [form.cat, form.source, form.sort, form.topic], apply);
</script>

<template>
    <Layout>
        <h1 class="text-3xl font-bold text-zinc-50">{{ t('projects') }}</h1>

        <div class="mt-6 flex flex-col gap-3 lg:flex-row">
            <input
                v-model="form.search"
                type="search"
                :placeholder="t('search')"
                :aria-label="t('search')"
                class="flex-1 rounded-lg border border-zinc-800 bg-zinc-900 px-4 py-2 text-zinc-100 placeholder:text-zinc-600 focus:border-amber-500 focus:outline-none"
            />
            <select v-model="form.cat" :aria-label="t('allCategories')" class="rounded-lg border border-zinc-800 bg-zinc-900 px-3 py-2 text-zinc-200">
                <option value="">{{ t('allCategories') }}</option>
                <option v-for="category in categories" :key="category.value" :value="category.value">
                    {{ categoryLabel(categories, category.value) }} ({{ category.count }})
                </option>
            </select>
            <select v-model="form.source" class="rounded-lg border border-zinc-800 bg-zinc-900 px-3 py-2 text-zinc-200">
                <option value="own">{{ t('sourceOwn') }}</option>
                <option value="all">{{ t('sourceAll') }}</option>
            </select>
            <select v-model="form.sort" class="rounded-lg border border-zinc-800 bg-zinc-900 px-3 py-2 text-zinc-200">
                <option value="stars">{{ t('sortStars') }}</option>
                <option value="downloads">{{ t('sortDownloads') }}</option>
                <option value="name">{{ t('sortName') }}</option>
            </select>
        </div>

        <div class="mt-4 flex items-center gap-3 text-sm text-zinc-500">
            <span>{{ t('results', { count: projects.total }) }}</span>
            <button
                v-if="form.topic"
                type="button"
                class="rounded-full border border-amber-500/40 px-2 py-0.5 font-mono text-xs text-amber-400"
                @click="form.topic = ''"
            >
                #{{ form.topic }} ✕ <span class="sr-only">{{ t('clearTopic') }}</span>
            </button>
        </div>

        <div v-if="projects.data.length" class="mt-6 grid gap-4 md:grid-cols-2 lg:grid-cols-3">
            <ProjectCard
                v-for="project in projects.data"
                :key="project.id"
                :project
                :categories
                @topic="(topic) => (form.topic = topic)"
            />
        </div>
        <p v-else class="mt-16 text-center text-zinc-500">{{ t('noResults') }}</p>

        <nav v-if="projects.last_page > 1" class="mt-10 flex items-center justify-between text-sm">
            <Link
                v-if="projects.prev_page_url"
                :href="projects.prev_page_url"
                preserve-scroll
                class="rounded-lg border border-zinc-800 px-4 py-2 hover:border-amber-500/50"
            >
                ← {{ t('previous') }}
            </Link>
            <span v-else />
            <span class="text-zinc-500">{{ t('page', { page: projects.current_page, last: projects.last_page }) }}</span>
            <Link
                v-if="projects.next_page_url"
                :href="projects.next_page_url"
                preserve-scroll
                class="rounded-lg border border-zinc-800 px-4 py-2 hover:border-amber-500/50"
            >
                {{ t('next') }} →
            </Link>
            <span v-else />
        </nav>
    </Layout>
</template>
