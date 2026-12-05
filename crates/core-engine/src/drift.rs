use core_joint::Drift;
use printer_profiles::MaterialProfile;

/// How far `resin` opens a fit drawn for it.
pub fn drift_of(resin: &MaterialProfile) -> Drift {
    Drift {
        hole_mm: resin.compensation.hole_drift_mm(),
        fit_mm: resin.compensation.fit_drift_mm(),
    }
}
