<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import { useI18n } from '../i18n';
import type { Locale, SharedProps } from '../types';

const page = usePage<SharedProps>();
const { t, url, stack, locale } = useI18n();

const section = computed(() => page.url.split('?')[0].split('/')[2] ?? '');

function switchTo(target: Locale): string {
    const [path, query] = page.url.split('?');
    const rest = path.split('/').slice(2).join('/');
    return `/${target}${rest ? '/' + rest : ''}${query ? '?' + query : ''}`;
}
</script>

<template>
    <div class="flex min-h-screen flex-col">
        <header class="sticky top-0 z-10 border-b border-zinc-800/80 bg-zinc-950/85 backdrop-blur">
            <nav class="mx-auto flex max-w-6xl items-center gap-6 px-4 py-3">
                <Link :href="url()" class="flex items-center gap-2 font-semibold text-zinc-100">
                    <span class="rounded-md bg-amber-500 px-1.5 py-0.5 font-mono text-xs text-zinc-950">JG</span>
                    <span class="hidden sm:inline">Jefferson Gonçalves</span>
                    <span class="rounded-full border border-amber-500/40 px-2 py-0.5 font-mono text-[11px] text-amber-400">{{ stack }}</span>
                </Link>
                <Link :href="url()" :class="section === '' ? 'text-amber-400' : 'text-zinc-400 hover:text-zinc-100'" class="text-sm">
                    {{ t('home') }}
                </Link>
                <Link
                    :href="url('/projects')"
                    :class="section === 'projects' ? 'text-amber-400' : 'text-zinc-400 hover:text-zinc-100'"
                    class="text-sm"
                >
                    {{ t('projects') }}
                </Link>
                <div class="ml-auto flex items-center gap-1">
                    <Link
                        v-for="code in page.props.locales"
                        :key="code"
                        :href="switchTo(code)"
                        :class="code === locale ? 'bg-zinc-800 text-zinc-100' : 'text-zinc-500 hover:text-zinc-200'"
                        class="rounded px-1.5 py-0.5 font-mono text-xs uppercase"
                    >
                        {{ code.slice(0, 2) }}
                    </Link>
                </div>
            </nav>
        </header>

        <main class="mx-auto w-full max-w-6xl flex-1 px-4 py-10">
            <slot />
        </main>

        <footer class="border-t border-zinc-800/80">
            <div class="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-2 px-4 py-6 text-sm text-zinc-500">
                <span>{{ t('poweredBy') }} · Inertia · Vue</span>
                <a :href="page.props.mainUrl" class="text-amber-400 hover:underline">{{ t('mainSite') }} →</a>
            </div>
        </footer>
    </div>
</template>
