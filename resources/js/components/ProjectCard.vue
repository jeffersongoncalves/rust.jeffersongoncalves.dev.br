<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { useI18n } from '../i18n';
import type { Category, Project, Section } from '../types';

withDefaults(defineProps<{ project: Project; categories: Category[]; section?: Section }>(), { section: 'projects' });
defineEmits<{ topic: [topic: string] }>();

const { t, url, title, categoryLabel, number, date } = useI18n();
</script>

<template>
    <article class="flex flex-col gap-3 rounded-xl border border-ink-800 bg-ink-900/50 p-5 transition hover:border-amber-500/40">
        <div class="flex items-start justify-between gap-3">
            <Link :href="url(`/${section}/${project.slug}`)" class="font-semibold break-all text-ink-100 hover:text-amber-400">
                {{ project.name }}
            </Link>
            <span class="shrink-0 rounded-full bg-ink-800 px-2 py-0.5 text-[11px] text-ink-300">
                {{ categoryLabel(categories, project.category) }}
            </span>
        </div>
        <p v-if="title(project)" class="line-clamp-2 text-sm text-ink-300">{{ title(project) }}</p>
        <div v-if="project.topics?.length" class="flex flex-wrap gap-1.5">
            <button
                v-for="topic in project.topics.slice(0, 4)"
                :key="topic"
                type="button"
                class="font-mono text-[11px] text-ink-400 hover:text-amber-400"
                @click="$emit('topic', topic)"
            >
                #{{ topic }}
            </button>
        </div>
        <div class="mt-auto flex items-center gap-4 text-xs text-ink-400">
            <span v-if="section === 'projects'">★ {{ number(project.stars) }} {{ t('stars') }}</span>
            <span v-else-if="project.published_at">{{ date(project.published_at) }}</span>
            <span v-if="project.downloads">↓ {{ project.downloads_label || number(project.downloads) }}</span>
            <span v-if="project.language" class="ml-auto">{{ project.language }}</span>
        </div>
    </article>
</template>
