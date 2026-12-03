use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use super::Localized;
use crate::actions;

const UPDATED: &str = "2026-12-03";

// Headings come from the main site; the sections are this port's own, since it
// runs no analytics, ads or visit log (the main site's policy describes those).
pub async fn index(Params(Localized { locale }): Params<Localized>) -> laravel::Result<Page> {
    let site = actions::site().await;
    let privacy = actions::copy(&site, locale, "privacy");
    let copy = json!({ "title": privacy["title"], "sub": privacy["sub"] });
    let email = site["social"]["email"].as_str().unwrap_or_default();
    let policy = policy(locale.short());
    let fill = |text: &Value| {
        text.as_str()
            .unwrap_or_default()
            .replace(":email", email)
            .replace(":date", UPDATED)
    };

    let sections: Vec<Value> = policy["sections"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|section| {
            json!({
                "h": section[0],
                "p": section[1].as_array().into_iter().flatten().map(fill).collect::<Vec<_>>(),
            })
        })
        .collect();

    head::merge(
        Head::new()
            .title(copy["title"].as_str().unwrap_or("Privacy policy"))
            .description(copy["sub"].as_str().unwrap_or_default()),
    );

    Ok(inertia::render(
        "Privacy",
        props! { copy, updated => fill(&policy["updated"]), sections },
    ))
}

fn policy(short: &str) -> Value {
    match short {
        "pt" => json!({
            "updated": "Última atualização: :date",
            "sections": [
                ["Quem é o responsável", ["Este site é mantido por Jefferson Gonçalves, desenvolvedor em Assis, SP, Brasil, controlador dos dados descritos aqui. Dúvidas sobre privacidade: :email."]],
                ["O que é registrado quando você visita", [
                    "Esta é a versão em Rust do site, uma cópia de leitura do catálogo do site principal. Ela não tem Google Analytics, anúncios nem registro de visitas.",
                    "O servidor só grava logs de erro da aplicação, que podem conter o caminho da página que falhou.",
                ]],
                ["Cookies", ["Somente cookies estritamente necessários: a sessão e a proteção de formulários (XSRF), cifrados e válidos por 2 horas. Nenhum cookie de rastreamento ou publicidade."]],
                ["Terceiros que processam dados", ["Cloudflare (DNS, entrega e proteção da rede) e a hospedagem do servidor. O conteúdo vem da API do site principal e o texto dos READMEs é buscado pelo servidor; imagens dentro de um README carregam de onde apontam, em geral o GitHub. Nenhum dado é vendido."]],
                ["Seus direitos", ["Pela LGPD e pelo GDPR você pode pedir acesso, correção ou exclusão de dados sobre você e se opor ao tratamento. Escreva para :email e você terá resposta em até 15 dias."]],
                ["Alterações", ["Esta política é atualizada quando o site muda; a data no topo mostra a última revisão."]],
            ],
        }),
        "es" => json!({
            "updated": "Última actualización: :date",
            "sections": [
                ["Quién es el responsable", ["Este sitio lo mantiene Jefferson Gonçalves, desarrollador en Assis, SP, Brasil, responsable de los datos descritos aquí. Consultas de privacidad: :email."]],
                ["Qué se registra cuando visitas", [
                    "Esta es la versión en Rust del sitio, una copia de solo lectura del catálogo del sitio principal. No tiene Google Analytics, anuncios ni registro de visitas.",
                    "El servidor solo guarda logs de errores de la aplicación, que pueden incluir la ruta de la página que falló.",
                ]],
                ["Cookies", ["Solo cookies estrictamente necesarias: la sesión y la protección de formularios (XSRF), cifradas y válidas por 2 horas. Ninguna cookie de seguimiento o publicidad."]],
                ["Terceros que tratan datos", ["Cloudflare (DNS, entrega y protección de la red) y el alojamiento del servidor. El contenido viene de la API del sitio principal y el texto de los READMEs lo obtiene el servidor; las imágenes de un README se cargan desde donde apuntan, normalmente GitHub. No se vende ningún dato."]],
                ["Tus derechos", ["Según la LGPD de Brasil y el RGPD de la UE puedes pedir acceso, corrección o eliminación de tus datos y oponerte a su tratamiento. Escribe a :email y recibirás respuesta en un plazo de 15 días."]],
                ["Cambios", ["Esta política se actualiza cuando cambia el sitio; la fecha de arriba indica la última revisión."]],
            ],
        }),
        "fr" => json!({
            "updated": "Dernière mise à jour : :date",
            "sections": [
                ["Responsable", ["Ce site est maintenu par Jefferson Gonçalves, développeur à Assis, SP, Brésil, responsable des données décrites ici. Questions de confidentialité : :email."]],
                ["Ce qui est enregistré lors de votre visite", [
                    "Ceci est la version Rust du site, une copie en lecture seule du catalogue du site principal. Elle n'utilise ni Google Analytics, ni publicité, ni journal des visites.",
                    "Le serveur n'enregistre que les journaux d'erreurs de l'application, qui peuvent contenir le chemin de la page en échec.",
                ]],
                ["Cookies", ["Uniquement des cookies strictement nécessaires : la session et la protection des formulaires (XSRF), chiffrés et valables 2 heures. Aucun cookie de suivi ou de publicité."]],
                ["Tiers qui traitent des données", ["Cloudflare (DNS, diffusion et protection du réseau) et l'hébergeur du serveur. Le contenu vient de l'API du site principal et le texte des README est récupéré par le serveur ; les images d'un README se chargent depuis leur source, en général GitHub. Aucune donnée n'est vendue."]],
                ["Vos droits", ["En vertu de la LGPD brésilienne et du RGPD, vous pouvez demander l'accès, la rectification ou la suppression de vos données et vous opposer à leur traitement. Écrivez à :email : réponse sous 15 jours."]],
                ["Modifications", ["Cette politique est mise à jour quand le site change ; la date en haut indique la dernière révision."]],
            ],
        }),
        "de" => json!({
            "updated": "Zuletzt aktualisiert: :date",
            "sections": [
                ["Verantwortlicher", ["Diese Seite wird von Jefferson Gonçalves betrieben, Entwickler in Assis, SP, Brasilien, Verantwortlicher für die hier beschriebenen Daten. Fragen zum Datenschutz: :email."]],
                ["Was bei einem Besuch erfasst wird", [
                    "Dies ist die Rust-Version der Seite, eine schreibgeschützte Kopie des Katalogs der Hauptseite. Sie nutzt weder Google Analytics noch Werbung noch ein Besuchsprotokoll.",
                    "Der Server speichert nur Fehlerprotokolle der Anwendung, die den Pfad der fehlgeschlagenen Seite enthalten können.",
                ]],
                ["Cookies", ["Nur unbedingt notwendige Cookies: die Sitzung und der Formularschutz (XSRF), verschlüsselt und 2 Stunden gültig. Keine Tracking- oder Werbe-Cookies."]],
                ["Drittanbieter, die Daten verarbeiten", ["Cloudflare (DNS, Auslieferung und Netzwerkschutz) und der Server-Hoster. Die Inhalte kommen von der API der Hauptseite, und den README-Text ruft der Server ab; Bilder in einem README laden von ihrer Quelle, meist GitHub. Es werden keine Daten verkauft."]],
                ["Ihre Rechte", ["Nach der brasilianischen LGPD und der DSGVO können Sie Auskunft, Berichtigung oder Löschung Ihrer Daten verlangen und der Verarbeitung widersprechen. Schreiben Sie an :email, Sie erhalten innerhalb von 15 Tagen eine Antwort."]],
                ["Änderungen", ["Diese Richtlinie wird aktualisiert, wenn sich die Seite ändert; das Datum oben zeigt die letzte Überarbeitung."]],
            ],
        }),
        _ => json!({
            "updated": "Last updated: :date",
            "sections": [
                ["Who is responsible", ["This site is maintained by Jefferson Gonçalves, a developer based in Assis, SP, Brazil, who is the controller of the data described here. Privacy questions: :email."]],
                ["What is recorded when you visit", [
                    "This is the Rust version of the site, a read-only copy of the main site's catalogue. It runs no Google Analytics, no ads and no visit log.",
                    "The server only keeps application error logs, which may include the path of the page that failed.",
                ]],
                ["Cookies", ["Strictly necessary cookies only: the session and the form protection (XSRF), encrypted and valid for 2 hours. No tracking or advertising cookies."]],
                ["Third parties that process data", ["Cloudflare (DNS, network delivery and protection) and the server's host. The content comes from the main site's API, and README text is fetched by the server; images inside a README load from where they point, usually GitHub. No data is sold."]],
                ["Your rights", ["Under Brazil's LGPD and the EU GDPR you can ask for access to, correction of or deletion of data about you, and object to its processing. Write to :email and you will get an answer within 15 days."]],
                ["Changes", ["This policy is updated when the site changes; the date at the top shows the latest revision."]],
            ],
        }),
    }
}
