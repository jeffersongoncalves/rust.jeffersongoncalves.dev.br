<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import Layout from '../../components/Layout.vue';
import ProjectCard from '../../components/ProjectCard.vue';
import { useI18n } from '../../i18n';
import type { Paginator, Project } from '../../types';

defineProps<{ section: 'articles' | 'news' | 'blog'; projects: Paginator<Project> }>();

const { t, url } = useI18n();
</script>

<template>
    <Layout>
        <h1 class="text-4xl text-ink-50 sm:text-5xl">{{ t(section) }}</h1>
        <p class="mt-4 max-w-2xl text-lg text-ink-300">{{ t(`${section}Sub`) }}</p>
        <a :href="url(`/${section}/feed`)" class="mt-3 inline-block font-mono text-xs text-amber-400 hover:text-amber-300">RSS</a>

        <div v-if="projects.data.length" class="mt-10 grid gap-4 md:grid-cols-2">
            <ProjectCard v-for="project in projects.data" :key="project.id" :project :categories="[]" :section />
        </div>
        <p v-else class="mt-16 text-center text-ink-400">{{ t(`${section}Empty`) }}</p>

        <nav v-if="projects.last_page > 1" class="mt-10 flex items-center justify-between text-sm">
            <Link v-if="projects.prev_page_url" :href="projects.prev_page_url" class="rounded-lg border border-ink-800 px-4 py-2 hover:border-amber-500/50">
                ← {{ t('previous') }}
            </Link>
            <span v-else />
            <span class="text-ink-400">{{ t('page', { page: projects.current_page, last: projects.last_page }) }}</span>
            <Link v-if="projects.next_page_url" :href="projects.next_page_url" class="rounded-lg border border-ink-800 px-4 py-2 hover:border-amber-500/50">
                {{ t('next') }} →
            </Link>
            <span v-else />
        </nav>
    </Layout>
</template>
