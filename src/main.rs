//! Générateur du site SOS Camille.
//!
//! Page statique unique, sans formulaire : quatre familles de technologies,
//! illustrées avec les mêmes icônes que le site FullInfra (Microsoft Fluent et
//! pictogrammes Lucide). Aucun JavaScript, aucune dépendance externe.

mod icons;

use std::path::PathBuf;
use std::process::ExitCode;

const SITE_TITLE: &str = "SOS Camille – Vulgarisation infra";

// ---------------------------------------------------------------------------
// Données
// ---------------------------------------------------------------------------

struct Tech {
    name: &'static str,
    note: &'static str,
    icon: &'static str,
}

struct Family {
    id: &'static str,
    number: &'static str,
    eyebrow: &'static str,
    title: &'static str,
    role: &'static str,
    icon: &'static str,
    techs: &'static [Tech],
}

const FAMILIES: [Family; 8] = [
    Family {
        id: "systemes",
        number: "01",
        eyebrow: "Systèmes",
        title: "Systèmes d'exploitation",
        role: "Le logiciel qui pilote le serveur et fait tourner les services : annuaire, web, fichiers, base de données.",
        icon: icons::WINDOWS_SERVER,
        techs: &[
            Tech {
                name: "Windows Server",
                note: "Annuaire, DNS, fichiers",
                icon: icons::WINDOWS_SERVER,
            },
            Tech {
                name: "Ubuntu Server",
                note: "Linux, web, conteneurs",
                icon: icons::SERVER,
            },
            Tech {
                name: "Debian",
                note: "Linux stable et durable",
                icon: icons::SERVER,
            },
            Tech {
                name: "CentOS / RHEL",
                note: "Linux d'entreprise",
                icon: icons::SERVER,
            },
        ],
    },
    Family {
        id: "virtualisation",
        number: "02",
        eyebrow: "Virtualisation",
        title: "Virtualisation",
        role: "Plusieurs serveurs sur une même machine physique : l'hyperviseur partage le processeur, la mémoire et le stockage.",
        icon: icons::LAYERS,
        techs: &[
            Tech {
                name: "VMware vSphere / ESXi",
                note: "Hyperviseur de référence",
                icon: icons::LAYERS,
            },
            Tech {
                name: "Microsoft Hyper-V",
                note: "Intégré à Windows Server",
                icon: icons::LAYERS,
            },
            Tech {
                name: "Proxmox VE",
                note: "Open source, KVM et LXC",
                icon: icons::LAYERS,
            },
        ],
    },
    Family {
        id: "sauvegarde",
        number: "03",
        eyebrow: "Sauvegarde",
        title: "Sauvegarde",
        role: "La copie qui permet de repartir après une panne, une erreur humaine ou une attaque. Trois copies, deux supports, une hors site.",
        icon: icons::BACKUP,
        techs: &[
            Tech {
                name: "Veeam",
                note: "Sauvegarde des VM",
                icon: icons::HARD_DRIVE,
            },
            Tech {
                name: "Rubrik",
                note: "Immuabilité, grande entreprise",
                icon: icons::SHIELD_CHECK,
            },
            Tech {
                name: "Commvault",
                note: "Multi-plateforme",
                icon: icons::HARD_DRIVE,
            },
            Tech {
                name: "Nakivo",
                note: "Prise en main rapide en PME",
                icon: icons::HARD_DRIVE,
            },
        ],
    },
    Family {
        id: "cloud",
        number: "04",
        eyebrow: "Cloud",
        title: "Cloud Computing",
        role: "Les mêmes briques, louées à la demande et facturées à l'usage : calcul, stockage et bases de données par Internet.",
        icon: icons::CLOUD,
        techs: &[
            Tech {
                name: "Microsoft Azure",
                note: "Microsoft, scénario hybride",
                icon: icons::AZURE,
            },
            Tech {
                name: "Amazon Web Services",
                note: "Catalogue le plus large",
                icon: icons::CLOUD,
            },
            Tech {
                name: "Google Cloud",
                note: "Données, IA et Kubernetes",
                icon: icons::CLOUD,
            },
            Tech {
                name: "Microsoft 365 · Entra ID",
                note: "Collaboration et identités",
                icon: icons::M365,
            },
        ],
    },
    Family {
        id: "supervision",
        number: "05",
        eyebrow: "Supervision",
        title: "Supervision",
        role: "Surveiller les serveurs, les services et les sauvegardes pour détecter une panne avant les utilisateurs : métriques, seuils, alertes et tableaux de bord.",
        icon: icons::ACTIVITY,
        techs: &[
            Tech {
                name: "Zabbix",
                note: "Métriques et alertes, open source",
                icon: icons::ACTIVITY,
            },
            Tech {
                name: "Centreon",
                note: "Supervision d'entreprise",
                icon: icons::GAUGE,
            },
            Tech {
                name: "PRTG",
                note: "Sondes réseau et serveurs",
                icon: icons::MONITOR,
            },
            Tech {
                name: "Grafana",
                note: "Tableaux de bord et observabilité",
                icon: icons::CHART_LINE,
            },
        ],
    },
    Family {
        id: "conteneurisation",
        number: "06",
        eyebrow: "Conteneurisation",
        title: "Conteneurisation",
        role: "Empaqueter une application avec ses dépendances dans une image, puis la déployer de façon identique du poste de développement au serveur, avec orchestration.",
        icon: icons::CONTAINERS,
        techs: &[
            Tech {
                name: "Docker",
                note: "Images et conteneurs",
                icon: icons::CONTAINER,
            },
            Tech {
                name: "Kubernetes",
                note: "Orchestration de conteneurs",
                icon: icons::BOXES,
            },
            Tech {
                name: "Podman",
                note: "Sans démon, rootless",
                icon: icons::BOX,
            },
            Tech {
                name: "OpenShift",
                note: "Kubernetes d'entreprise",
                icon: icons::BLOCKS,
            },
        ],
    },
    Family {
        id: "reseau",
        number: "07",
        eyebrow: "Réseau",
        title: "Réseau",
        role: "Faire circuler les flux entre les serveurs, les postes et Internet : commutation locale, routage entre réseaux et filtrage des accès.",
        icon: icons::NETWORK,
        techs: &[
            Tech {
                name: "Switch",
                note: "Commutation locale, VLAN",
                icon: icons::NETWORK,
            },
            Tech {
                name: "Routeur",
                note: "Routage entre réseaux",
                icon: icons::ROUTER,
            },
            Tech {
                name: "Firewall",
                note: "Filtrage et périmètre",
                icon: icons::FIREWALL,
            },
            Tech {
                name: "WiFi",
                note: "Bornes, contrôleur, SSID",
                icon: icons::WIFI,
            },
        ],
    },
    Family {
        id: "securite",
        number: "08",
        eyebrow: "Sécurité",
        title: "Sécurité",
        role: "Protéger les postes, les serveurs et le réseau : détection des logiciels malveillants, surveillance des intrusions et réponse aux incidents.",
        icon: icons::DEFENDER,
        techs: &[
            Tech {
                name: "Antivirus",
                note: "Postes et serveurs",
                icon: icons::SHIELD,
            },
            Tech {
                name: "IDS",
                note: "Détection d'intrusion",
                icon: icons::RADAR,
            },
            Tech {
                name: "IPS",
                note: "Blocage en temps réel",
                icon: icons::SHIELD_ALERT,
            },
            Tech {
                name: "EDR",
                note: "Détection et réponse",
                icon: icons::SCAN_EYE,
            },
        ],
    },
];

// ---------------------------------------------------------------------------
// Styles
// ---------------------------------------------------------------------------

const CSS: &str = r##"
  :root {
    --bg: #ffffff;
    --soft: #f4f8fb;
    --text: #242424;
    --muted: #616161;
    --accent: #0067b8;
    --accent-2: #0078d4;
    --border: #dcdcdc;
    --font: 'Segoe UI', SegoeUI, Arial, sans-serif;
    --container: 1160px;
  }

  *, *::before, *::after { box-sizing: border-box; }

  html { scroll-behavior: smooth; scroll-padding-top: 92px; }

  body {
    margin: 0;
    background: var(--bg);
    color: var(--text);
    font-family: var(--font);
    font-size: 16px;
    line-height: 1.65;
  }

  h1, h2, h3 { font-family: var(--font); font-weight: 600; margin: 0; }
  p { margin: 0; }
  a { color: inherit; text-decoration: none; }

  a:focus-visible, summary:focus-visible {
    outline: 2px solid var(--text);
    outline-offset: 4px;
  }

  .container { width: min(var(--container), calc(100% - 48px)); margin-inline: auto; }

  .skip-link {
    position: fixed;
    top: -80px;
    left: 20px;
    z-index: 100;
    padding: 12px 16px;
    background: var(--accent);
    color: #fff;
    font-size: 14px;
  }
  .skip-link:focus { top: 12px; }

  .ico { display: inline-grid; place-items: center; flex: none; }
  .ico svg { display: block; width: 100%; height: 100%; }

  .icon-box > svg { display: block; width: 42px; height: 42px; }

  /* ---------- Entête ---------- */
  .site-header {
    position: sticky;
    top: 0;
    z-index: 20;
    height: 72px;
    background: #fff;
    border-bottom: 1px solid #e8e8e8;
  }

  .header-inner { height: 100%; display: flex; align-items: center; justify-content: space-between; gap: 28px; }

  .logo { display: inline-flex; align-items: center; gap: 10px; font-size: 22px; font-weight: 600; letter-spacing: -0.4px; }

  .logo-symbol {
    width: 34px;
    height: 34px;
    display: grid;
    place-items: center;
    border-radius: 3px;
    background: var(--accent);
    color: #fff;
    font-size: 15px;
    font-weight: 700;
  }

  .site-header nav { display: flex; align-items: center; gap: 24px; font-size: 14px; }

  .site-header nav a { color: #424242; }
  .site-header nav a:hover { color: var(--accent); text-decoration: underline; text-underline-offset: 5px; }

  /* ---------- Entête de page ---------- */
  .hero {
    padding: 56px 0 44px;
    text-align: center;
    background: linear-gradient(105deg, #e7f1fb, #f1f7fc 50%, #eaf4fa);
    border-bottom: 1px solid #e4edf5;
  }

  .hero-kicker {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 1.4px;
    color: #4e6c86;
    margin-bottom: 18px;
  }

  .hero h1 {
    font-size: clamp(30px, 4vw, 46px);
    line-height: 1.15;
    letter-spacing: -1.2px;
    color: #202f3d;
  }

  .hero-desc {
    max-width: 64ch;
    margin: 16px auto 0;
    font-size: 18px;
    line-height: 1.65;
    color: #435b70;
  }

  .shortcuts {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 10px;
    max-width: 780px;
    margin: 32px auto 0;
  }

  .shortcut {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    padding: 16px 8px;
    font-size: 13px;
    color: #343434;
    border-radius: 3px;
  }

  .shortcut .ico { width: 36px; height: 36px; color: var(--accent-2); }
  .shortcut:hover { background: #f6f9fc; color: var(--accent); }

  /* ---------- Familles ---------- */
  .family { padding: 52px 0 46px; border-bottom: 1px solid #ededed; }
  .family:last-of-type { border-bottom: 0; }

  .family-head { display: flex; align-items: flex-start; gap: 20px; margin-bottom: 26px; }

  .icon-box {
    width: 64px;
    height: 64px;
    flex: none;
    display: grid;
    place-items: center;
    background: var(--soft);
    border-radius: 3px;
    color: var(--accent-2);
  }

  .icon-box .ico { width: 42px; height: 42px; }

  .eyebrow {
    display: block;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 1.1px;
    text-transform: uppercase;
    color: var(--accent);
  }

  .family h2 { margin: 2px 0 6px; font-size: clamp(24px, 2.6vw, 31px); letter-spacing: -0.5px; }

  .family-head p { max-width: 72ch; font-size: 14px; line-height: 1.7; color: var(--muted); }

  .tech-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    gap: 16px;
  }

  .tech-card {
    display: flex;
    gap: 14px;
    align-items: flex-start;
    padding: 18px;
    background: #fff;
    border: 1px solid var(--border);
    border-radius: 3px;
    transition: border-color 0.15s ease, box-shadow 0.15s ease;
  }

  .tech-card:hover { border-color: #a3b7c6; box-shadow: 0 3px 12px #24405512; }

  .tech-card .ico { width: 30px; height: 30px; margin-top: 2px; color: var(--accent-2); }

  .tech-card h3 { font-size: 16px; line-height: 1.35; }
  .tech-card p { margin-top: 4px; font-size: 13px; line-height: 1.55; color: var(--muted); }

  /* ---------- Pied de page ---------- */
  .site-footer { background: #f2f2f2; border-top: 1px solid #e6e6e6; padding: 30px 0; }

  .footer-inner {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: center;
    text-align: center;
    gap: 14px 32px;
    font-size: 12.5px;
    color: #616161;
  }

  .footer-inner strong { color: #424242; }

  @media (max-width: 900px) {
    .site-header nav { display: none; }
    .shortcuts { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .shortcuts .shortcut:last-child:nth-child(odd) {
      grid-column: 1 / -1;
      justify-self: center;
      width: min(100%, 220px);
    }
  }

  @media (max-width: 620px) {
    .container { width: calc(100% - 32px); }
    .hero { padding: 38px 0 32px; }
    .hero-desc { font-size: 16px; }
    .family { padding: 38px 0 34px; }
    .family-head { gap: 14px; }
    .icon-box { width: 54px; height: 54px; }
    .icon-box .ico { width: 36px; height: 36px; }
    .icon-box > svg { width: 36px; height: 36px; }
    .tech-grid { grid-template-columns: 1fr; }
  }

  @media (prefers-reduced-motion: reduce) {
    html { scroll-behavior: auto; }
    *, *::before, *::after { transition: none !important; }
  }

  @media (forced-colors: active) {
    .tech-card, .icon-box { border: 1px solid CanvasText; }
  }

  @media print {
    .site-header, .shortcuts { display: none; }
    .family { break-inside: avoid; }
    .tech-card { box-shadow: none; }
  }
"##;

// ---------------------------------------------------------------------------
// Rendu
// ---------------------------------------------------------------------------

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn nav() -> String {
    let mut items = String::new();
    for family in &FAMILIES {
        items.push_str(&format!(
            "        <a href=\"#{id}\">{label}</a>\n",
            id = family.id,
            label = escape(short_label(family.id))
        ));
    }
    format!("    <nav aria-label=\"Navigation principale\">\n{items}    </nav>\n")
}

fn short_label(id: &str) -> &'static str {
    match id {
        "systemes" => "Systèmes",
        "virtualisation" => "Virtualisation",
        "sauvegarde" => "Sauvegarde",
        "cloud" => "Cloud",
        "supervision" => "Supervision",
        "conteneurisation" => "Conteneurs",
        "reseau" => "Réseau",
        _ => "Sécurité",
    }
}

fn shortcuts() -> String {
    let mut out = String::new();
    for family in &FAMILIES {
        out.push_str(&format!(
            r##"      <a class="shortcut" href="#{id}">
        <span class="ico" aria-hidden="true">{icon}</span>
        <span>{label}</span>
      </a>
"##,
            id = family.id,
            icon = family.icon,
            label = escape(short_label(family.id))
        ));
    }
    out
}

fn techs_html(family: &Family) -> String {
    let mut out = String::new();
    for tech in family.techs {
        out.push_str(&format!(
            r##"        <article class="tech-card">
          <span class="ico" aria-hidden="true">{icon}</span>
          <div>
            <h3>{name}</h3>
            <p>{note}</p>
          </div>
        </article>
"##,
            icon = tech.icon,
            name = escape(tech.name),
            note = escape(tech.note)
        ));
    }
    out
}

fn family_html(family: &Family) -> String {
    format!(
        r##"    <section class="family" id="{id}" aria-labelledby="{id}-titre">
      <div class="container">
        <div class="family-head">
          <span class="icon-box" aria-hidden="true">{icon}</span>
          <div>
            <span class="eyebrow">{number} · {eyebrow}</span>
            <h2 id="{id}-titre">{title}</h2>
            <p>{role}</p>
          </div>
        </div>
        <div class="tech-grid">
{techs}        </div>
      </div>
    </section>
"##,
        id = family.id,
        icon = family.icon,
        number = family.number,
        eyebrow = escape(family.eyebrow),
        title = escape(family.title),
        role = escape(family.role),
        techs = techs_html(family)
    )
}

fn render() -> String {
    let mut body = String::new();

    body.push_str(&format!(
        r##"  <section class="hero" id="top">
    <div class="container">
      <p class="hero-kicker">SOS CAMILLE</p>
      <h1>Vulgarisation infra</h1>
      <p class="hero-desc">
        Systèmes d'exploitation, virtualisation, sauvegarde, cloud, supervision,
        conteneurisation, réseau et sécurité : les briques d'un serveur d'entreprise, situées et expliquées simplement.
      </p>
      <div class="shortcuts">
{shortcuts}      </div>
    </div>
  </section>

"##,
        shortcuts = shortcuts()
    ));

    for family in &FAMILIES {
        body.push_str(&family_html(family));
    }

    body.push_str(
        r##"  <footer class="site-footer">
    <div class="container footer-inner">
      <p><strong>SOS Camille</strong> — vulgarisation de l'infrastructure.</p>
    </div>
  </footer>
"##,
    );

    let mut html = String::new();
    html.push_str("<!DOCTYPE html>\n<html lang=\"fr\">\n<head>\n<meta charset=\"utf-8\">\n");
    html.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    html.push_str(&format!("<title>{}</title>\n", escape(SITE_TITLE)));
    html.push_str(
        "<meta name=\"description\" content=\"Systèmes d'exploitation, virtualisation, sauvegarde, cloud, supervision, conteneurisation, réseau et sécurité : les briques d'un serveur d'entreprise, expliquées simplement.\">\n",
    );
    html.push_str("<meta name=\"theme-color\" content=\"#f4f8fb\">\n");
    html.push_str("<meta name=\"color-scheme\" content=\"light\">\n");
    html.push_str(&format!(
        "<meta property=\"og:title\" content=\"{}\">\n",
        escape(SITE_TITLE)
    ));
    html.push_str(
        "<meta property=\"og:description\" content=\"Comprendre l'infrastructure : huit familles de technologies, illustrées avec des icônes officielles.\">\n",
    );
    html.push_str("<meta property=\"og:type\" content=\"website\">\n");
    html.push_str(
        "<link rel=\"icon\" href=\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Crect width='64' height='64' rx='10' fill='%230067b8'/%3E%3Ctext x='32' y='44' font-family='Segoe UI,sans-serif' font-size='32' font-weight='600' fill='%23ffffff' text-anchor='middle'%3EV%3C/text%3E%3C/svg%3E\">\n",
    );
    html.push_str("<style>");
    html.push_str(CSS);
    html.push_str("</style>\n</head>\n<body>\n\n");
    html.push_str("<a class=\"skip-link\" href=\"#contenu\">Aller au contenu</a>\n\n");
    html.push_str("<header class=\"site-header\">\n  <div class=\"container header-inner\">\n");
    html.push_str(
        "    <a class=\"logo\" href=\"#top\"><span class=\"logo-symbol\">S</span><span>SOS Camille</span></a>\n",
    );
    html.push_str(&nav());
    html.push_str("  </div>\n</header>\n\n<main id=\"contenu\">\n");
    html.push_str(&body);
    html.push_str("</main>\n\n</body>\n</html>\n");
    html
}

fn main() -> ExitCode {
    let mut out_path = PathBuf::from("index.html");
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("Usage : vulgait [--out CHEMIN]");
                println!("Génère la page unique de présentation (index.html par défaut).");
                return ExitCode::SUCCESS;
            }
            "-o" | "--out" => match args.next() {
                Some(path) => out_path = PathBuf::from(path),
                None => {
                    eprintln!("erreur : --out attend un chemin");
                    return ExitCode::from(2);
                }
            },
            other => out_path = PathBuf::from(other),
        }
    }

    let html = render();
    if let Err(err) = std::fs::write(&out_path, html.as_bytes()) {
        eprintln!(
            "erreur : écriture impossible dans {} : {err}",
            out_path.display()
        );
        return ExitCode::FAILURE;
    }
    println!(
        "index généré : {} ({} octets)",
        out_path.display(),
        html.len()
    );
    ExitCode::SUCCESS
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn familles_et_technologies() {
        let html = render();
        let total: usize = FAMILIES.iter().map(|f| f.techs.len()).sum();
        assert_eq!(total, 31);
        assert_eq!(html.matches("class=\"tech-card\"").count(), total);
        for family in &FAMILIES {
            assert!(html.contains(&format!("id=\"{}\"", family.id)));
            for tech in family.techs {
                assert!(
                    html.contains(tech.name),
                    "technologie absente : {}",
                    tech.name
                );
            }
        }
    }

    #[test]
    fn aucun_formulaire_ni_script() {
        let html = render();
        assert!(!html.contains("<form"));
        assert!(!html.contains("<input"));
        assert!(!html.contains("<script"));
        assert!(!html.contains("checkbox"));
    }

    #[test]
    fn icones_du_site_fullinfra() {
        let html = render();
        assert!(html.contains(icons::WINDOWS_SERVER));
        assert!(html.contains(icons::AZURE));
        assert!(html.contains(icons::BACKUP));
        assert!(html.contains("M12.83 2.18")); // chemin Lucide layers
    }

    #[test]
    fn navigation_et_liens() {
        let html = render();
        for family in &FAMILIES {
            assert!(html.contains(&format!("href=\"#{}\"", family.id)));
        }
        assert!(html.contains("lang=\"fr\""));
    }

    #[test]
    fn aucune_ressource_externe() {
        let html = render();
        for line in html.lines().filter(|l| l.contains("http")) {
            assert!(
                line.contains("http://www.w3.org/2000/svg"),
                "URL inattendue : {line}"
            );
        }
        assert!(!html.contains("cdn."));
        assert!(!html.contains("googleapis"));
    }

    #[test]
    fn echappement() {
        assert_eq!(escape("Backup & Restore"), "Backup &amp; Restore");
        assert_eq!(escape("d'accord"), "d&#39;accord");
        assert_eq!(escape("<b>"), "&lt;b&gt;");
    }

    #[test]
    fn rendu_deterministe() {
        assert_eq!(render(), render());
    }
}
