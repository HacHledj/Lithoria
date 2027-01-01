//! Écran de chargement dessiné par le processeur, avant que la carte graphique ne soit prête.

use fontdue::{Font, FontSettings};
use std::num::NonZeroU32;
use std::sync::Arc;
use winit::window::Window;

const FOND: u32 = 0x000C_0C14;
const OR: u32 = 0x00E6_C86E;
const GRIS: u32 = 0x00A0_A0AA;

pub fn afficher(window: &Arc<Window>) -> Result<(), softbuffer::SoftBufferError> {
    let taille = window.inner_size();
    let (Some(largeur), Some(hauteur)) = (
        NonZeroU32::new(taille.width),
        NonZeroU32::new(taille.height),
    ) else {
        return Ok(());
    };
    let contexte = softbuffer::Context::new(window.clone())?;
    let mut surface = softbuffer::Surface::new(&contexte, window.clone())?;
    surface.resize(largeur, hauteur)?;
    // Le fond d'abord : charger la police prend assez de temps pour laisser voir du blanc.
    let mut image = surface.buffer_mut()?;
    image.fill(FOND);
    image.present()?;
    let mut image = surface.buffer_mut()?;
    dessiner(&mut image, taille.width as usize, taille.height as usize);
    image.present()
}

fn dessiner(image: &mut [u32], largeur: usize, hauteur: usize) {
    image.fill(FOND);
    let Ok(police) = Font::from_bytes(
        include_bytes!("../assets/fonts/DejaVuSans.ttf").as_slice(),
        FontSettings::default(),
    ) else {
        return;
    };
    let titre = (hauteur as f32 / 10.0).clamp(24.0, 96.0);
    let milieu = hauteur as f32 / 2.0;
    ecrire_centre(image, largeur, &police, "LITHORIA", titre, milieu, OR);
    ecrire_centre(
        image,
        largeur,
        &police,
        "Chargement…",
        titre / 3.0,
        milieu + titre * 0.8,
        GRIS,
    );
}

/// Écrit `texte` centré horizontalement, posé sur la ligne de base `base`.
fn ecrire_centre(
    image: &mut [u32],
    largeur: usize,
    police: &Font,
    texte: &str,
    taille: f32,
    base: f32,
    couleur: u32,
) {
    let longueur: f32 = texte
        .chars()
        .map(|c| police.metrics(c, taille).advance_width)
        .sum();
    let mut x = (largeur as f32 - longueur) / 2.0;
    for c in texte.chars() {
        let (m, couverture) = police.rasterize(c, taille);
        let gauche = x as i32 + m.xmin;
        let haut = base as i32 - m.height as i32 - m.ymin;
        for (i, &alpha) in couverture.iter().enumerate() {
            let px = gauche + (i % m.width) as i32;
            let py = haut + (i / m.width) as i32;
            if px < 0 || py < 0 || px as usize >= largeur {
                continue;
            }
            if let Some(pixel) = image.get_mut(py as usize * largeur + px as usize) {
                *pixel = melanger(*pixel, couleur, alpha);
            }
        }
        x += m.advance_width;
    }
}

fn melanger(fond: u32, couleur: u32, alpha: u8) -> u32 {
    let a = u32::from(alpha);
    [16, 8, 0].iter().fold(0, |resultat, decalage| {
        let f = (fond >> decalage) & 0xFF;
        let c = (couleur >> decalage) & 0xFF;
        resultat | (((f * (255 - a) + c * a) / 255) << decalage)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texte_centre_et_coupe_aux_bords() {
        let (l, h) = (800, 600);
        let mut image = vec![0; l * h];
        dessiner(&mut image, l, h);
        let colonnes: Vec<usize> = (0..image.len())
            .filter(|&i| image[i] != FOND)
            .map(|i| i % l)
            .collect();
        let gauche = *colonnes.iter().min().expect("texte dessiné");
        let droite = *colonnes.iter().max().expect("texte dessiné");
        assert!(gauche.abs_diff(l - 1 - droite) < 10);

        // Une fenêtre plus étroite que le titre ne doit pas déborder.
        dessiner(&mut vec![0; 40 * 30], 40, 30);
    }
}
