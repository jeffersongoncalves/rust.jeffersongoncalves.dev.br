<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import Layout from '../components/Layout.vue';
import ProjectCard from '../components/ProjectCard.vue';
import { useI18n } from '../i18n';
import type { Category, Project } from '../types';

defineProps<{
    featured: Project[];
    stats: { total: number; mine: number; filament: number; laravel: number };
    categories: Category[];
}>();

const { t, url, number } = useI18n();

function byTopic(topic: string) {
    router.get(url('/projects'), { topic, source: 'all' });
}
</script>

<template>
    <Layout>
        <section class="py-10">
            <h1 class="max-w-3xl text-4xl font-bold tracking-tight text-zinc-50 sm:text-5xl">{{ t('heroTitle') }}</h1>
            <p class="mt-5 max-w-2xl text-lg text-zinc-400">{{ t('heroText') }}</p>
            <Link
                :href="url('/projects')"
                class="mt-8 inline-flex rounded-lg bg-amber-500 px-5 py-2.5 font-medium text-zinc-950 hover:bg-amber-400"
            >
                {{ t('browse') }} →
            </Link>
        </section>

        <section class="grid grid-cols-2 gap-4 lg:grid-cols-4">
            <div
                v-for="[value, label] in [
                    [stats.total, t('statTotal')],
                    [stats.mine, t('statMine')],
                    [stats.filament, t('statFilament')],
                    [stats.laravel, t('statLaravel')],
                ]"
                :key="String(label)"
                class="rounded-xl border border-zinc-800 bg-zinc-900/50 p-5"
            >
                <div class="text-3xl font-bold text-amber-400">{{ number(Number(value)) }}</div>
                <div class="mt-1 text-sm text-zinc-400">{{ label }}</div>
            </div>
        </section>

        <section v-if="featured.length" class="mt-14">
            <div class="mb-5 flex items-center justify-between">
                <h2 class="text-xl font-semibold text-zinc-100">{{ t('featured') }}</h2>
                <Link :href="url('/projects')" class="text-sm text-amber-400 hover:underline">{{ t('viewAll') }} →</Link>
            </div>
            <div class="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
                <ProjectCard v-for="project in featured" :key="project.id" :project :categories @topic="byTopic" />
            </div>
        </section>
    </Layout>
</template>
