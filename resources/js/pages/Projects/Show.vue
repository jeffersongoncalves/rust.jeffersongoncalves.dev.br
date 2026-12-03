<script setup lang="ts">
import { Deferred, Link, router } from '@inertiajs/vue3';
import { computed } from 'vue';
import Layout from '../../components/Layout.vue';
import { useI18n } from '../../i18n';
import type { Category, Project, Section } from '../../types';

const props = defineProps<{ project: Project; categories: Category[]; section: Section; has_readme: boolean; readme?: string | null }>();

const { t, url, title, categoryLabel, number, content } = useI18n();

const back = computed(() =>
    ({ projects: `← ${t('back')}`, articles: t('backArticles'), news: t('backNews'), blog: t('backBlog'), links: t('backLinks') })[props.section],
);

// Editorial rows and sites/videos/channels point at someone else's page instead of carrying a README...
const external = computed(() => {
    const cta = (
        { article: 'readArticle', news: 'readNews', youtube_video: 'watchVideo', youtube_channel: 'openChannel', website: 'visitSite' } as const
    )[props.project.category as 'article'];
    const href = props.project.docs_url || props.project.demo_url || props.project.github_url;

    return cta && href ? { cta, href } : null;
});

const links = computed(() =>
    [
        ['GitHub', props.project.github_url],
        ['Packagist', props.project.packagist_url],
        ['npm', props.project.npm_url],
        ['Docs', props.project.docs_url],
        ['Demo', props.project.demo_url],
    ].filter((link): link is [string, string] => Boolean(link[1])),
);

function byTopic(topic: string) {
    router.get(url('/projects'), { topic, source: 'all' });
}
</script>

<template>
    <Layout>
        <Link :href="url(`/${section}`)" class="text-sm text-ink-400 hover:text-amber-400">{{ back }}</Link>

        <header class="mt-6 border-b border-ink-800 pb-8">
            <div class="flex flex-wrap items-center gap-3">
                <h1 class="text-4xl break-all text-ink-50">{{ project.name }}</h1>
                <span class="rounded-full bg-ink-800 px-2.5 py-0.5 text-xs text-ink-300">
                    {{ categoryLabel(categories, project.category) }}
                </span>
            </div>
            <p v-if="title(project)" class="mt-3 max-w-3xl text-lg text-ink-300">{{ title(project) }}</p>

            <div class="mt-5 flex flex-wrap items-center gap-x-6 gap-y-2 text-sm text-ink-300">
                <span>★ {{ number(project.stars) }} {{ t('stars') }}</span>
                <span v-if="project.downloads">↓ {{ project.downloads_label || number(project.downloads) }} {{ t('downloads') }}</span>
                <span v-if="project.language">{{ project.language }}</span>
                <span v-if="project.license">{{ project.license }}</span>
                <span v-if="project.versions?.length" class="font-mono text-xs">{{ project.versions.join(' · ') }}</span>
            </div>

            <div v-if="links.length" class="mt-5 flex flex-wrap gap-2">
                <a
                    v-for="[label, href] in links"
                    :key="label"
                    :href="href"
                    target="_blank"
                    rel="noopener"
                    class="rounded-lg border border-ink-800 px-3 py-1.5 text-sm text-ink-200 hover:border-amber-500/50 hover:text-amber-400"
                >
                    {{ label }} ↗
                </a>
            </div>

            <div v-if="project.topics?.length" class="mt-5 flex flex-wrap gap-2">
                <button
                    v-for="topic in project.topics"
                    :key="topic"
                    type="button"
                    class="font-mono text-xs text-ink-400 hover:text-amber-400"
                    @click="byTopic(topic)"
                >
                    #{{ topic }}
                </button>
            </div>
        </header>

        <!-- Content HTML is sanitized by the main site before export. -->
        <div v-if="content(project)" class="readme mt-10 max-w-4xl" v-html="content(project)" />

        <a
            v-if="external"
            :href="external.href"
            target="_blank"
            rel="noopener"
            class="mt-10 inline-flex rounded-lg bg-amber-500 px-5 py-2.5 font-medium text-ink-950 hover:bg-amber-400"
        >
            {{ t(external.cta) }} ↗
        </a>

        <Deferred v-else-if="has_readme" data="readme">
            <template #fallback>
                <p class="mt-10 animate-pulse text-ink-400">{{ t('readmeLoading') }}</p>
            </template>
            <!-- README HTML is sanitized by the main site before export. -->
            <div v-if="readme" class="readme mt-10 max-w-4xl" v-html="readme" />
            <p v-else class="mt-10 text-ink-400">{{ t('readmeEmpty') }}</p>
        </Deferred>
    </Layout>
</template>
