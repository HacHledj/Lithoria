//! Lithoria — HUD : formes géométriques pour les modules (cœur, étoile, etc.).
//!
//! Fonctions pures : elles produisent des listes de points (x, y) en pixels,
//! à dessiner avec `Moteur3D::ui_polygone`. Aucun rendu ici.

/// Cœur centré sur (cx, cy), tenant dans une boîte de `largeur` × `hauteur`.
pub fn coeur(cx: f32, cy: f32, largeur: f32, hauteur: f32) -> Vec<(f32, f32)> {
    let mut bruts = Vec::new();
    let n = 60;
    for i in 0..n {
        let t = i as f32 / n as f32 * std::f32::consts::TAU;
        let x = 16.0 * t.sin().powi(3);
        let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
        bruts.push((x, -y)); // repère écran : y vers le bas
    }
    normaliser(&bruts, cx, cy, largeur, hauteur)
}

/// Étoile à `branches` pointes (5 par défaut), centrée sur (cx, cy).
pub fn etoile(cx: f32, cy: f32, rayon: f32, branches: usize) -> Vec<(f32, f32)> {
    let mut pts = Vec::new();
    let n = branches.max(3);
    let interieur = rayon * 0.45;
    for i in 0..n * 2 {
        let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / n as f32;
        let r = if i % 2 == 0 { rayon } else { interieur };
        pts.push((cx + r * angle.cos(), cy + r * angle.sin()));
    }
    pts
}

/// Polygone régulier à `cotes` côtés, centré sur (cx, cy), un sommet vers le haut.
pub fn polygone_regulier(
    cx: f32,
    cy: f32,
    rayon: f32,
    cotes: usize,
    rotation: f32,
) -> Vec<(f32, f32)> {
    let n = cotes.max(3);
    (0..n)
        .map(|i| {
            let angle = -std::f32::consts::FRAC_PI_2
                + rotation
                + i as f32 * std::f32::consts::TAU / n as f32;
            (cx + rayon * angle.cos(), cy + rayon * angle.sin())
        })
        .collect()
}

/// Triangle pointant vers le haut, dont les sommets du bas sont alignés
/// avec ceux du pentagone de même rayon (polygone régulier à 5 côtés).
/// `rayon` est le rayon circonscrit, comme pour les autres badges.
pub fn triangle(cx: f32, cy: f32, rayon: f32) -> Vec<(f32, f32)> {
    // Triangle équilatéral dont le sommet du haut et la base sont alignés
    // avec le pentagone de même rayon : sommet du haut à -rayon,
    // base à +0.8090*rayon. La largeur de base est agrandie pour que les
    // trois côtés soient égaux.
    let bas_y = 0.809_017 * rayon;
    let hauteur = rayon + bas_y;
    let demi_base = hauteur / 3.0_f32.sqrt();
    vec![
        (cx, cy - rayon),
        (cx + demi_base, cy + bas_y),
        (cx - demi_base, cy + bas_y),
    ]
}

/// Losange (carré tourné) centré sur (cx, cy).
pub fn losange(cx: f32, cy: f32, demi_largeur: f32, demi_hauteur: f32) -> Vec<(f32, f32)> {
    vec![
        (cx, cy - demi_hauteur),
        (cx + demi_largeur, cy),
        (cx, cy + demi_hauteur),
        (cx - demi_largeur, cy),
    ]
}

/// Garde la partie du polygone au-dessus (ou sur) la ligne horizontale
/// `y_max`. Sert à remplir une jauge (cœur, etc.) selon un ratio.
pub fn couper_haut(points: &[(f32, f32)], y_max: f32) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    if points.len() < 3 {
        return out;
    }
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        let a_dedans = a.1 <= y_max;
        let b_dedans = b.1 <= y_max;
        if a_dedans && b_dedans {
            out.push(b);
        } else if a_dedans != b_dedans {
            let t = (y_max - a.1) / (b.1 - a.1);
            out.push((a.0 + (b.0 - a.0) * t, y_max));
            if b_dedans {
                out.push(b);
            }
        }
    }
    out
}

/// Garde la partie du polygone au-dessous (ou sur) la ligne horizontale
/// `y_min`. Sert à remplir une jauge qui se vide par le haut.
pub fn couper_bas(points: &[(f32, f32)], y_min: f32) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    if points.len() < 3 {
        return out;
    }
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        let a_dedans = a.1 >= y_min;
        let b_dedans = b.1 >= y_min;
        if a_dedans && b_dedans {
            out.push(b);
        } else if a_dedans != b_dedans {
            let t = (y_min - a.1) / (b.1 - a.1);
            out.push((a.0 + (b.0 - a.0) * t, y_min));
            if b_dedans {
                out.push(b);
            }
        }
    }
    out
}

/// Met des points dans le repère écran pour qu'ils tiennent dans la boîte
/// centrée sur (cx, cy) de taille `largeur` × `hauteur`.
fn normaliser(
    points: &[(f32, f32)],
    cx: f32,
    cy: f32,
    largeur: f32,
    hauteur: f32,
) -> Vec<(f32, f32)> {
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for &(x, y) in points {
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }
    let w = (max_x - min_x).max(1e-6);
    let h = (max_y - min_y).max(1e-6);
    points
        .iter()
        .map(|&(x, y)| {
            (
                cx + ((x - min_x) / w - 0.5) * largeur,
                cy + ((y - min_y) / h - 0.5) * hauteur,
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coeur_dans_sa_boite() {
        let pts = coeur(100.0, 80.0, 120.0, 100.0);
        assert_eq!(pts.len(), 60);
        for &(x, y) in &pts {
            assert!((40.0 - 0.01..=160.0 + 0.01).contains(&x));
            assert!((30.0 - 0.01..=130.0 + 0.01).contains(&y));
        }
        // Le cœur a une pointe en bas (y maximal) et deux lobes en haut.
        let bas = pts
            .iter()
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
            .unwrap();
        assert!(bas.1 <= 130.0 + 0.01);
    }

    #[test]
    fn couper_haut_garde_la_partie_haute() {
        let carre = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        let vide = couper_haut(&carre, -5.0);
        assert!(vide.len() < 3);
        let plein = couper_haut(&carre, 20.0);
        assert_eq!(plein.len(), 4);
        let moitie = couper_haut(&carre, 5.0);
        assert!(moitie.len() >= 3);
        assert!(moitie.iter().all(|p| p.1 <= 5.0 + 0.001));
    }

    #[test]
    fn couper_bas_garde_la_partie_basse() {
        let carre = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        let vide = couper_bas(&carre, 20.0);
        assert!(vide.len() < 3);
        let plein = couper_bas(&carre, -5.0);
        assert_eq!(plein.len(), 4);
        let moitie = couper_bas(&carre, 5.0);
        assert!(moitie.len() >= 3);
        assert!(moitie.iter().all(|p| p.1 >= 5.0 - 0.001));
    }

    #[test]
    fn coeur_rempli_en_entier() {
        let pts = coeur(170.0, 222.0, 130.0, 116.0);
        let bas = pts.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
        let plein = couper_haut(&pts, bas);
        assert_eq!(plein.len(), pts.len());
    }

    #[test]
    fn etoile_et_polygones() {
        let e = etoile(50.0, 50.0, 20.0, 5);
        assert_eq!(e.len(), 10);
        for (x, y) in e {
            let d = ((x - 50.0).powi(2) + (y - 50.0).powi(2)).sqrt();
            assert!(d <= 20.0 + 0.01);
        }
        assert_eq!(polygone_regulier(0.0, 0.0, 10.0, 6, 0.0).len(), 6);
        assert_eq!(losange(0.0, 0.0, 5.0, 8.0).len(), 4);
    }
}
