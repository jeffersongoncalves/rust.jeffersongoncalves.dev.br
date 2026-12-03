<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { reactive, watch } from 'vue';
import Layout from '../../components/Layout.vue';
import ProjectCard from '../../components/ProjectCard.vue';
import { useI18n } from '../../i18n';
import type { Category, Paginator, Project } from '../../types';

type LinkCategory = 'website' | 'youtube_channel' | 'youtube_video' | 'learning_resource' | 'awesome_list';

const props = defineProps<{ projects: Paginator<Project>; filters: { search: string; cat: string }; categories: Category[] }>();

const { t, url } = useI18n();
const form = reactive({ ...props.filters });

let timer: ReturnType<typeof setTimeout> | undefined;

function apply() {
    const query = Object.fromEntries(Object.entries(form).filter(([, value]) => value !== ''));
    router.get(url('/links'), query, { preserveState: true, preserveScroll: true, replace: true });
}

watch(
    () => form.search,
    () => {
        clearTimeout(timer);
        timer = setTimeout(apply, 300);
    },
);
watch(() => form.cat, apply);
</script>

<template>
    <Layout>
        <h1 class="text-4xl text-ink-50 sm:text-5xl">{{ t('links') }}</h1>
        <p class="mt-4 max-w-2xl text-lg text-ink-300">{{ t('linksSub') }}</p>

        <div class="mt-8 flex flex-col gap-3 sm:flex-row sm:items-center">
            <input
                v-model="form.search"
                type="search"
                :placeholder="t('linksSearch')"
                :aria-label="t('linksSearch')"
                class="rounded-lg border border-ink-800 bg-ink-900 px-4 py-2 text-ink-100 placeholder:text-ink-600 focus:border-amber-500 focus:outline-none sm:w-64"
            />
            <div class="flex flex-wrap gap-2">
                <button
                    v-for="option in [{ value: '', label: t('allLinks') }, ...categories.map((c) => ({ value: c.value, label: t(c.value as LinkCategory) }))]"
                    :key="option.value"
                    type="button"
                    :class="form.cat === option.value ? 'border-amber-500/60 text-amber-400' : 'border-ink-800 text-ink-300 hover:text-ink-100'"
                    class="rounded-full border px-3 py-1 text-sm"
                    @click="form.cat = option.value"
                >
                    {{ option.label }}
                </button>
            </div>
        </div>

        <div v-if="projects.data.length" class="mt-8 grid gap-4 md:grid-cols-2 lg:grid-cols-3">
            <ProjectCard v-for="project in projects.data" :key="project.id" :project :categories section="links" />
        </div>
        <p v-else class="mt-16 text-center text-ink-400">{{ t('noResults') }}</p>

        <nav v-if="projects.last_page > 1" class="mt-10 flex items-center justify-between text-sm">
            <Link v-if="projects.prev_page_url" :href="projects.prev_page_url" preserve-scroll class="rounded-lg border border-ink-800 px-4 py-2 hover:border-amber-500/50">
                ← {{ t('previous') }}
            </Link>
            <span v-else />
            <span class="text-ink-400">{{ t('page', { page: projects.current_page, last: projects.last_page }) }}</span>
            <Link v-if="projects.next_page_url" :href="projects.next_page_url" preserve-scroll class="rounded-lg border border-ink-800 px-4 py-2 hover:border-amber-500/50">
                {{ t('next') }} →
            </Link>
            <span v-else />
        </nav>
    </Layout>
</template>
