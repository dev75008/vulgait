//! Icônes de la page.
//!
//! Reprises telles quelles du site FullInfra : icônes officielles Microsoft
//! (Azure, Sauvegarde) et pictogrammes Lucide (licence ISC, v0.468) pour les
//! concepts génériques. Aucune police d'icônes, aucune requête réseau.

/// Windows Server — dessin maison de FullInfra.
pub const WINDOWS_SERVER: &str = r##"<svg class="icon-svg" viewBox="0 0 48 48" fill="none" aria-hidden="true"><rect x="7" y="4" width="34" height="40" rx="3" fill="#e8f3fc" stroke="#0078d4" stroke-width="2"/><path d="M12 13H36M12 22H36M12 31H36" stroke="#0078d4" stroke-width="2"/><circle cx="34" cy="38" r="2" fill="#0078d4"/><path d="M13 9H16M13 18H16M13 27H16" stroke="#0078d4" stroke-width="2"/></svg>"##;

/// Lot 1 du jeu Lucide `server`.
pub const SERVER: &str = r##"<svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect width="20" height="8" x="2" y="2" rx="2" ry="2"/><rect width="20" height="8" x="2" y="14" rx="2" ry="2"/><line x1="6" x2="6.01" y1="6" y2="6"/><line x1="6" x2="6.01" y1="18" y2="18"/></svg>"##;

/// Lucide `layers` (hyperviseur, couches).
pub const LAYERS: &str = r##"<svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83z"/><path d="M2 12a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9A1 1 0 0 0 22 12"/><path d="M2 17a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9A1 1 0 0 0 22 17"/></svg>"##;

/// Lucide `hard-drive` (baie, support de sauvegarde).
pub const HARD_DRIVE: &str = r##"<svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><line x1="22" x2="2" y1="12" y2="12"/><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/><line x1="6" x2="6.01" y1="16" y2="16"/><line x1="10" x2="10.01" y1="16" y2="16"/></svg>"##;

/// Lucide `shield-check` (protection, immuabilité).
pub const SHIELD_CHECK: &str = r##"<svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="m9 12 2 2 4-4"/></svg>"##;

/// Lucide `cloud` (cloud public).
pub const CLOUD: &str = r##"<svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M17.5 19H9a7 7 0 1 1 6.71-9h1.79a4.5 4.5 0 1 1 0 9Z"/></svg>"##;

/// Icône officielle Microsoft « Azure », copiée de FullInfra.
pub const AZURE: &str = include_str!("../assets/icons/azure.svg");

/// Icône officielle Microsoft « Sauvegarde », copiée de FullInfra.
pub const BACKUP: &str = include_str!("../assets/icons/backup.svg");

/// Icône officielle Microsoft 365, copiée de FullInfra.
pub const M365: &str = include_str!("../assets/icons/m365.svg");
