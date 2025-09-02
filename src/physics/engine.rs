use crate::core::models::CosmicLaw;
use crate::physics::constants::*;
use std::f64::consts::PI;

pub struct AdvancedPhysicsEngine {
    laws: CosmicLaw,
    alpha: f64,
    // cosmic_timeline: Vec<f64>, // Diferentes épocas cosmológicas
}

impl AdvancedPhysicsEngine {
    pub fn new(laws: CosmicLaw) -> Self {
        let alpha = laws.e.powi(2) / (4.0 * PI * EPSILON_0 * H_BAR * C);
        // let cosmic_timeline = vec![...]; //

        Self {
            laws,
            alpha,
            // cosmic_timeline,
        }
    }

    // MEJORA FÍSICA 1: Modelo QCD Realista
    pub fn realistic_qcd_binding(&self, _quark_mass: f64) -> f64 {
        let lambda_qcd_kg = LAMBDA_QCD * 1.783e-36; // Convert GeV to kg
        let confinement_energy = self.laws.alpha_s * lambda_qcd_kg * C.powi(2);
        let perturbative_correction = 1.0 + self.laws.alpha_s / PI;
        confinement_energy * perturbative_correction
    }

    pub fn get_realistic_hadron_masses(&self) -> (f64, f64) {
        let qcd_binding_up = self.realistic_qcd_binding(self.laws.mass_up_quark);
        let qcd_binding_down = self.realistic_qcd_binding(self.laws.mass_down_quark);

        let mass_proton = 2.0 * self.laws.mass_up_quark
            + self.laws.mass_down_quark
            + qcd_binding_up
            + qcd_binding_down;
        let mass_neutron = self.laws.mass_up_quark
            + 2.0 * self.laws.mass_down_quark
            + qcd_binding_up
            + qcd_binding_down;

        (mass_proton, mass_neutron)
    }

    // MEJORA FÍSICA 2: Cosmología Avanzada
    pub fn cosmological_viability(&self) -> f64 {
        let critical_density = 3.0 * self.laws.g.powi(2) / (8.0 * PI * self.laws.g);
        let total_density = critical_density + self.laws.dark_energy_density;

        // Ecuaciones de Friedmann simplificadas
        let expansion_parameter = (8.0 * PI * self.laws.g * total_density / 3.0).sqrt();
        let age_universe = 2.0 / (3.0 * expansion_parameter);

        // El universo debe durar al menos 1 Gyr para formar estructuras complejas
        if age_universe < 3.16e16 {
            // 1 billion years in seconds
            return 0.0;
        }

        // Pero no tanto que se expanda demasiado rápido para formar estructuras
        if age_universe > HUBBLE_TIME * 10.0 {
            return (HUBBLE_TIME * 10.0 / age_universe).powf(2.0);
        }

        1.0
    }

    // MEJORA FÍSICA 3: Nucleosíntesis con Secciones Eficaces
    pub fn nuclear_cross_section(&self, reaction_type: &str) -> f64 {
        let (m_proton, _) = self.get_realistic_hadron_masses();
        let thermal_energy = K_B * 1e9; // BBN temperature ~1 GK

        match reaction_type {
            "p_p_fusion" => {
                let gamow_energy = 2.0 * PI * self.alpha * (m_proton * thermal_energy / 2.0).sqrt();
                let tunnel_probability = (-gamow_energy / thermal_energy).exp();
                tunnel_probability * 1e-45 // Typical nuclear cross section
            }
            "d_p_fusion" => {
                // Deuterium burning - much easier than p-p
                let reduced_mass = m_proton * 2.0 * m_proton / (m_proton + 2.0 * m_proton);
                let gamow_energy =
                    2.0 * PI * self.alpha * (reduced_mass * thermal_energy / 2.0).sqrt();
                (-gamow_energy / thermal_energy).exp() * 1e-42
            }
            _ => 0.0,
        }
    }

    pub fn primordial_nucleosynthesis_success(&self) -> f64 {
        let (m_proton, m_neutron) = self.get_realistic_hadron_masses();
        let mass_diff = m_neutron - m_proton;

        // Must have correct mass difference for BBN
        let target_diff = 2.305e-30; // ~1.29 MeV
        if mass_diff <= 0.0 {
            return 0.0;
        }

        let pp_cross_section = self.nuclear_cross_section("p_p_fusion");
        let dp_cross_section = self.nuclear_cross_section("d_p_fusion");

        // BBN success requires both reactions to be viable
        let pp_viability = if pp_cross_section > 1e-50 { 1.0 } else { 0.0 };
        let dp_viability = if dp_cross_section > 1e-47 { 1.0 } else { 0.0 };

        let mass_diff_score = (-((mass_diff - target_diff) / target_diff).powi(2) / 0.02).exp();

        pp_viability * dp_viability * mass_diff_score
    }

    // MEJORA FÍSICA 4: Formación Estelar Sofisticada
    pub fn stellar_formation_epoch(&self) -> f64 {
        let jeans_mass = self.calculate_jeans_mass();
        let stellar_lifetime = self.main_sequence_lifetime(jeans_mass);

        // Stars must live long enough to synthesize heavy elements
        let minimum_lifetime = 1e6 * 365.25 * 24.0 * 3600.0; // 1 Myr in seconds
        if stellar_lifetime < minimum_lifetime {
            return 0.0;
        }

        // But not so long that they never evolve
        let maximum_lifetime = 1e11 * 365.25 * 24.0 * 3600.0; // 100 Gyr
        if stellar_lifetime > maximum_lifetime {
            return (maximum_lifetime / stellar_lifetime).sqrt();
        }

        1.0
    }

    pub fn calculate_jeans_mass(&self) -> f64 {
        let temperature = 100.0; // Typical molecular cloud temperature in K
        let (m_proton, _) = self.get_realistic_hadron_masses();
        let sound_speed = (K_B * temperature / m_proton).sqrt();
        let density = 1e-18; // Typical molecular cloud density kg/m³

        (PI * sound_speed.powi(3) / (self.laws.g * density).sqrt()).powf(1.5)
    }

    pub fn main_sequence_lifetime(&self, stellar_mass: f64) -> f64 {
        let luminosity = (stellar_mass / M_SOLAR).powf(3.5);
        let fuel_mass = 0.1 * stellar_mass; // ~10% of mass available for fusion
        let energy_per_kg = 6.4e14; // J/kg for H->He fusion

        (fuel_mass * energy_per_kg) / (luminosity * 3.828e26) // Solar luminosity
    }

    // MEJORA FÍSICA 5: Creación de Elementos Pesados
    pub fn heavy_element_creation(&self) -> f64 {
        let stellar_core_temp = 1e8; // 100 million K - carbon burning temperature
        let thermal_energy = K_B * stellar_core_temp;

        // Carbon formation via triple-alpha process
        let _he4_mass = 4.0 * self.get_realistic_hadron_masses().0; // Approximation
        let alpha_particle_energy = 3.0 * thermal_energy;

        // Hoyle resonance - requires fine-tuning of nuclear forces
        let resonance_energy = 7.65e6 * 1.602e-19; // 7.65 MeV in Joules
        let energy_match =
            (-((alpha_particle_energy - resonance_energy) / resonance_energy).powi(2) / 0.01).exp();

        // Also needs strong force to be in right range
        let alpha_s_optimal = 0.118;
        let alpha_s_score =
            (-((self.laws.alpha_s - alpha_s_optimal) / alpha_s_optimal).powi(2) / 0.001).exp();

        energy_match * alpha_s_score
    }

    pub fn black_hole_formation_potential(&self) -> f64 {
        let chandrasekhar = self.chandrasekhar_mass();
        let tov_limit = chandrasekhar * 2.16; // Approximate TOV limit

        // Need massive stars to form black holes
        let typical_massive_star = 25.0 * M_SOLAR;

        if tov_limit < typical_massive_star {
            1.0 // Black holes form readily
        } else {
            (typical_massive_star / tov_limit).powf(2.0)
        }
    }

    pub fn chandrasekhar_mass(&self) -> f64 {
        let (m_proton, _) = self.get_realistic_hadron_masses();
        if m_proton <= 0.0 || self.laws.g <= 0.0 {
            return 0.0;
        }

        let mu_e = 2.0; // Mean molecular weight per electron
        (H_BAR * C / self.laws.g).powf(1.5) / (m_proton * mu_e).powi(2)
    }
}

// --- FUNCIÓN DE FITNESS MEJORADA ---
pub fn calculate_enhanced_fitness(laws: &CosmicLaw) -> (f64, u8) {
    let engine = AdvancedPhysicsEngine::new(laws.clone());
    let (mass_proton, mass_neutron) = engine.get_realistic_hadron_masses();

    // Puerta de entrada: Viabilidad atómica básica
    if mass_proton >= mass_neutron || mass_proton + laws.mass_electron <= mass_neutron {
        return (0.0, 0);
    }

    let mut fitness = 0.0;
    let mut complexity_level = 0;

    // NIVEL 0: Viabilidad Cosmológica (peso: 0.1)
    let cosmic_viability = engine.cosmological_viability();
    if cosmic_viability < 0.1 {
        return (0.0, 0);
    }
    fitness += 0.1 * cosmic_viability;

    // NIVEL 1: Nucleosíntesis Primordial (peso: 0.2)
    let nucleosynthesis_score = engine.primordial_nucleosynthesis_success();
    fitness += 0.2 * nucleosynthesis_score;

    if nucleosynthesis_score > 0.3 {
        complexity_level = 1;

        // NIVEL 2: Formación Estelar (peso: 0.3)
        let stellar_score = engine.stellar_formation_epoch();
        fitness += 0.3 * stellar_score;

        if stellar_score > 0.4 {
            complexity_level = 2;

            // NIVEL 3: Creación de Elementos Pesados (peso: 0.2)
            let heavy_elements_score = engine.heavy_element_creation();
            fitness += 0.2 * heavy_elements_score;

            if heavy_elements_score > 0.5 {
                complexity_level = 3;

                // NIVEL 4: Potencial de Agujeros Negros (peso: 0.2)
                let black_hole_score = engine.black_hole_formation_potential();
                fitness += 0.2 * black_hole_score;

                if black_hole_score > 0.6 {
                    complexity_level = 4;

                    // NIVEL 5: Reproducción Cósmica (bonus)
                    if black_hole_score > 0.8 && heavy_elements_score > 0.7 {
                        complexity_level = 5;
                        fitness += 0.1; // Bonus for reproductive potential
                    }
                }
            }
        }
    }

    (fitness.min(1.2), complexity_level) // Allow slight overflow for exceptional universes
}
