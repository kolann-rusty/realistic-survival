//! Les effets et les défis des cartes du printemps. Mode d'emploi : `docs/lots/cartes-socle.md`.

use mod_api::{LevelRef, PlayerRef, ServerHost};

use crate::domaine::cartes::Evenement;

/// Une carte s'expose, commence, finit ou est conjurée.
pub fn evenement(_h: &mut dyn ServerHost, _e: &Evenement) {}

/// Une fois par seconde et par joueur.
pub fn seconde(_h: &mut dyn ServerHost, _joueur: PlayerRef) {}

/// Une fois par seconde et par niveau chargé.
pub fn seconde_du_monde(_h: &mut dyn ServerHost, _ici: LevelRef) {}

/// Un joueur s'en va.
pub fn oublier(_uuid: u128) {}

/// Le monde se ferme.
pub fn oublier_le_monde() {}
