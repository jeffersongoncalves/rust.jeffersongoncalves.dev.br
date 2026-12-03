<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import Layout from '../components/Layout.vue';
import { useI18n } from '../i18n';

type Localized = Record<string, string>;

defineProps<{
    copy: Record<string, string> | null;
    common: Record<string, string> | null;
    timeline: { year: string; title: Localized; period: Localized; desc: Localized; stack: string[]; parallel: boolean }[] | null;
    education: { period: string; title: Localized; school: string }[] | null;
    principles: { title: Localized; desc: Localized }[] | null;
    github: string | null;
}>();

const { url, locale } = useI18n();

function tr(value: Localized): string {
    return value[locale.value.slice(0, 2)] || value.en || '';
}
</script>

<template>
    <Layout>
        <h1 class="text-4xl text-ink-50 sm:text-5xl">
            {{ copy?.title_1 }}<br />
            <span class="text-ink-400 italic">{{ copy?.title_2 }}</span>
        </h1>

        <div class="mt-10 grid gap-10 lg:grid-cols-12">
            <div class="lg:col-span-7">
                <p class="text-lg text-ink-200">{{ copy?.intro }}</p>
                <p class="mt-6 text-ink-300">{{ copy?.intro_2 }}</p>
            </div>
            <dl class="flex flex-col gap-3 self-start rounded-xl border border-ink-800 bg-ink-900/50 p-5 font-mono text-sm text-ink-100 lg:col-span-5">
                <div class="mb-1 text-xs text-ink-500">{{ copy?.metadata }}</div>
                <div v-for="[label, value] in [
                    [copy?.location, 'Assis, SP — BR'],
                    [copy?.timezone, 'BRT (UTC-3)'],
                    [copy?.experience, copy?.experience_v],
                    [copy?.main_stack, 'Laravel · Filament'],
                    [copy?.github_label, '@jeffersongoncalves'],
                ]" :key="label" class="flex justify-between gap-4">
                    <dt class="text-ink-500">{{ label }}</dt>
                    <dd>{{ value }}</dd>
                </div>
                <div class="flex justify-between gap-4">
                    <dt class="text-ink-500">{{ copy?.availability }}</dt>
                    <dd class="text-moss-500">{{ copy?.open }}</dd>
                </div>
            </dl>
        </div>

        <section class="mt-20 grid gap-10 lg:grid-cols-12">
            <div class="lg:col-span-4">
                <h2 class="font-mono text-xs tracking-widest text-amber-400 uppercase">{{ copy?.eyebrow_timeline }}</h2>
                <p class="mt-4 text-3xl text-ink-50">{{ copy?.timeline_title }}<br />{{ copy?.timeline_title_2 }}</p>
                <p class="mt-4 text-sm text-ink-300">{{ copy?.timeline_sub }}</p>
            </div>
            <ol class="flex flex-col gap-10 lg:col-span-8">
                <li v-for="entry in timeline ?? []" :key="entry.year + tr(entry.title)" class="grid grid-cols-[5rem_1fr] gap-4">
                    <span class="font-mono text-sm text-amber-400">{{ entry.year }}</span>
                    <div>
                        <h3 class="text-lg text-ink-100">{{ tr(entry.title) }}</h3>
                        <div class="font-mono text-xs text-ink-400">
                            {{ tr(entry.period) }}<template v-if="entry.parallel"> · {{ copy?.parallel }}</template>
                        </div>
                        <p class="mt-2 text-sm text-ink-300">{{ tr(entry.desc) }}</p>
                        <div class="mt-3 flex flex-wrap gap-2">
                            <span v-for="tech in entry.stack" :key="tech" class="rounded-full bg-ink-800 px-2 py-0.5 font-mono text-[11px] text-ink-300">{{ tech }}</span>
                        </div>
                    </div>
                </li>
            </ol>
        </section>

        <section class="mt-14 border-t border-ink-800 pt-10">
            <h2 class="font-mono text-xs text-ink-500">{{ copy?.education }}</h2>
            <div class="mt-4 grid gap-4 md:grid-cols-2">
                <div v-for="school in education ?? []" :key="school.school + school.period" class="rounded-xl border border-ink-800 bg-ink-900/50 p-5">
                    <div class="font-mono text-xs text-amber-400">{{ school.period }}</div>
                    <h3 class="mt-2 text-ink-100">{{ tr(school.title) }}</h3>
                    <p class="mt-1 text-sm text-ink-400">{{ school.school }}</p>
                </div>
            </div>
        </section>

        <section class="mt-20">
            <h2 class="font-mono text-xs tracking-widest text-amber-400 uppercase">{{ copy?.eyebrow_principles }}</h2>
            <p class="mt-4 text-3xl text-ink-50">{{ copy?.principles_title }}</p>
            <div class="mt-8 grid gap-4 md:grid-cols-2">
                <div v-for="(principle, i) in principles ?? []" :key="i" class="rounded-xl border border-ink-800 bg-ink-900/50 p-5">
                    <div class="font-mono text-sm text-amber-400">{{ String(i + 1).padStart(2, '0') }}</div>
                    <h3 class="mt-3 text-lg text-ink-100">{{ tr(principle.title) }}</h3>
                    <p class="mt-3 text-sm text-ink-300">{{ tr(principle.desc) }}</p>
                </div>
            </div>
        </section>

        <section class="mt-20 flex flex-wrap items-end justify-between gap-6">
            <div>
                <h2 class="text-3xl text-ink-50">{{ copy?.cta_title }}</h2>
                <p class="mt-4 max-w-2xl text-ink-300">{{ copy?.cta_body }}</p>
            </div>
            <div class="flex flex-wrap gap-3">
                <Link :href="url('/projects')" class="rounded-lg bg-amber-500 px-4 py-2 text-sm font-medium text-ink-950 hover:bg-amber-400">
                    {{ common?.view_projects }}
                </Link>
                <a v-if="github" :href="github" target="_blank" rel="noopener" class="rounded-lg border border-ink-700 px-4 py-2 text-sm text-ink-100 hover:border-amber-500/40">
                    {{ common?.view_github }}
                </a>
            </div>
        </section>
    </Layout>
</template>
