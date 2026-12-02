import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import type { Category, Locale, Project, SharedProps } from './types';

const en = {
    home: 'Home',
    projects: 'Projects',
    mainSite: 'Main site',
    heroTitle: 'Laravel, Filament & open source',
    heroText:
        'Packages, plugins and tools I build and maintain. This copy of the site is a port: same catalogue, rendered by {stack} with Inertia and Vue.',
    browse: 'Browse projects',
    statTotal: 'projects in the catalogue',
    statMine: 'built or maintained by me',
    statFilament: 'Filament plugins',
    statLaravel: 'Laravel packages',
    featured: 'Featured',
    viewAll: 'View all',
    search: 'Search by name or repo…',
    allCategories: 'All categories',
    sourceOwn: 'My projects',
    sourceAll: 'Everything',
    sortStars: 'Most stars',
    sortDownloads: 'Most downloads',
    sortName: 'Name',
    results: '{count} results',
    noResults: 'No projects match these filters.',
    clearTopic: 'Clear topic',
    previous: 'Previous',
    next: 'Next',
    page: 'Page {page} of {last}',
    readmeLoading: 'Loading README…',
    readmeEmpty: 'This project has no README to show.',
    stars: 'stars',
    downloads: 'downloads',
    back: 'Back to projects',
    poweredBy: 'Running on Laravel for {stack}',
    errorTitle: 'Something went wrong',
    notFound: 'Page not found',
};

type Messages = typeof en;

const messages: Record<Locale, Messages> = {
    en,
    pt_BR: {
        home: 'Início',
        projects: 'Projetos',
        mainSite: 'Site principal',
        heroTitle: 'Laravel, Filament e open source',
        heroText:
            'Pacotes, plugins e ferramentas que crio e mantenho. Esta cópia do site é um port: mesmo catálogo, renderizado por {stack} com Inertia e Vue.',
        browse: 'Ver projetos',
        statTotal: 'projetos no catálogo',
        statMine: 'criados ou mantidos por mim',
        statFilament: 'plugins Filament',
        statLaravel: 'pacotes Laravel',
        featured: 'Destaques',
        viewAll: 'Ver todos',
        search: 'Buscar por nome ou repositório…',
        allCategories: 'Todas as categorias',
        sourceOwn: 'Meus projetos',
        sourceAll: 'Tudo',
        sortStars: 'Mais estrelas',
        sortDownloads: 'Mais downloads',
        sortName: 'Nome',
        results: '{count} resultados',
        noResults: 'Nenhum projeto com esses filtros.',
        clearTopic: 'Limpar tópico',
        previous: 'Anterior',
        next: 'Próxima',
        page: 'Página {page} de {last}',
        readmeLoading: 'Carregando README…',
        readmeEmpty: 'Este projeto não tem README para mostrar.',
        stars: 'estrelas',
        downloads: 'downloads',
        back: 'Voltar para projetos',
        poweredBy: 'Rodando em Laravel para {stack}',
        errorTitle: 'Algo deu errado',
        notFound: 'Página não encontrada',
    },
    es: {
        home: 'Inicio',
        projects: 'Proyectos',
        mainSite: 'Sitio principal',
        heroTitle: 'Laravel, Filament y código abierto',
        heroText:
            'Paquetes, plugins y herramientas que creo y mantengo. Esta copia del sitio es un port: el mismo catálogo, renderizado por {stack} con Inertia y Vue.',
        browse: 'Ver proyectos',
        statTotal: 'proyectos en el catálogo',
        statMine: 'creados o mantenidos por mí',
        statFilament: 'plugins de Filament',
        statLaravel: 'paquetes de Laravel',
        featured: 'Destacados',
        viewAll: 'Ver todos',
        search: 'Buscar por nombre o repositorio…',
        allCategories: 'Todas las categorías',
        sourceOwn: 'Mis proyectos',
        sourceAll: 'Todo',
        sortStars: 'Más estrellas',
        sortDownloads: 'Más descargas',
        sortName: 'Nombre',
        results: '{count} resultados',
        noResults: 'Ningún proyecto coincide con estos filtros.',
        clearTopic: 'Quitar tema',
        previous: 'Anterior',
        next: 'Siguiente',
        page: 'Página {page} de {last}',
        readmeLoading: 'Cargando README…',
        readmeEmpty: 'Este proyecto no tiene README para mostrar.',
        stars: 'estrellas',
        downloads: 'descargas',
        back: 'Volver a proyectos',
        poweredBy: 'Funcionando con Laravel para {stack}',
        errorTitle: 'Algo salió mal',
        notFound: 'Página no encontrada',
    },
    fr: {
        home: 'Accueil',
        projects: 'Projets',
        mainSite: 'Site principal',
        heroTitle: 'Laravel, Filament et open source',
        heroText:
            'Packages, plugins et outils que je crée et maintiens. Cette copie du site est un port : le même catalogue, rendu par {stack} avec Inertia et Vue.',
        browse: 'Voir les projets',
        statTotal: 'projets dans le catalogue',
        statMine: 'créés ou maintenus par moi',
        statFilament: 'plugins Filament',
        statLaravel: 'packages Laravel',
        featured: 'À la une',
        viewAll: 'Tout voir',
        search: 'Rechercher par nom ou dépôt…',
        allCategories: 'Toutes les catégories',
        sourceOwn: 'Mes projets',
        sourceAll: 'Tout',
        sortStars: "Plus d'étoiles",
        sortDownloads: 'Plus de téléchargements',
        sortName: 'Nom',
        results: '{count} résultats',
        noResults: 'Aucun projet ne correspond à ces filtres.',
        clearTopic: 'Effacer le sujet',
        previous: 'Précédent',
        next: 'Suivant',
        page: 'Page {page} sur {last}',
        readmeLoading: 'Chargement du README…',
        readmeEmpty: "Ce projet n'a pas de README à afficher.",
        stars: 'étoiles',
        downloads: 'téléchargements',
        back: 'Retour aux projets',
        poweredBy: 'Propulsé par Laravel pour {stack}',
        errorTitle: "Une erreur s'est produite",
        notFound: 'Page introuvable',
    },
    de: {
        home: 'Start',
        projects: 'Projekte',
        mainSite: 'Hauptseite',
        heroTitle: 'Laravel, Filament & Open Source',
        heroText:
            'Pakete, Plugins und Tools, die ich baue und pflege. Diese Kopie der Seite ist ein Port: derselbe Katalog, gerendert von {stack} mit Inertia und Vue.',
        browse: 'Projekte ansehen',
        statTotal: 'Projekte im Katalog',
        statMine: 'von mir gebaut oder gepflegt',
        statFilament: 'Filament-Plugins',
        statLaravel: 'Laravel-Pakete',
        featured: 'Empfohlen',
        viewAll: 'Alle ansehen',
        search: 'Nach Name oder Repository suchen…',
        allCategories: 'Alle Kategorien',
        sourceOwn: 'Meine Projekte',
        sourceAll: 'Alles',
        sortStars: 'Meiste Sterne',
        sortDownloads: 'Meiste Downloads',
        sortName: 'Name',
        results: '{count} Ergebnisse',
        noResults: 'Keine Projekte für diese Filter.',
        clearTopic: 'Thema entfernen',
        previous: 'Zurück',
        next: 'Weiter',
        page: 'Seite {page} von {last}',
        readmeLoading: 'README wird geladen…',
        readmeEmpty: 'Dieses Projekt hat kein README.',
        stars: 'Sterne',
        downloads: 'Downloads',
        back: 'Zurück zu den Projekten',
        poweredBy: 'Läuft auf Laravel für {stack}',
        errorTitle: 'Etwas ist schiefgelaufen',
        notFound: 'Seite nicht gefunden',
    },
};

export function useI18n() {
    const page = usePage<SharedProps>();
    const locale = computed<Locale>(() => page.props.locale ?? 'en');
    const stack = computed(() => (page.props.stack === 'rust' ? 'Rust' : 'Go'));

    function t(key: keyof Messages, replace: Record<string, string | number> = {}): string {
        let text = (messages[locale.value] ?? en)[key];
        for (const [name, value] of Object.entries({ stack: stack.value, ...replace })) {
            text = text.replace(`{${name}}`, String(value));
        }
        return text;
    }

    function url(path = ''): string {
        return `/${locale.value}${path}`;
    }

    function title(project: Project): string {
        const short = locale.value.slice(0, 2);
        return project.title?.[short] || project.title?.en || '';
    }

    function categoryLabel(categories: Category[], value: string): string {
        const category = categories.find((c) => c.value === value);
        return category?.labels?.[locale.value] || category?.labels?.en || value;
    }

    function number(value: number): string {
        return new Intl.NumberFormat(locale.value.replace('_', '-'), { notation: 'compact' }).format(value);
    }

    return { locale, stack, t, url, title, categoryLabel, number };
}
