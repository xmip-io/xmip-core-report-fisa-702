#![forbid(unsafe_code)]
//! Section 702 of the Foreign Intelligence Surveillance Act of 1978, 50
//! U.S.C. § 1881a, as reauthorized by the Reforming Intelligence and
//! Securing America Act, Pub. L. 118-49 (ADR-0072, amendment 2026-12-09).
//!
//! The Attorney General and the Director of National Intelligence direct
//! an electronic communication service provider to furnish all
//! information, facilities or assistance to acquire the communications of
//! persons reasonably believed to be outside the United States, in secrecy
//! (§ 1881a(i)(1)(A)). A provider is any of § 1881(b)(4)'s, which the
//! Act's section 25 widened by subparagraph (E) to any other service
//! provider with access to equipment that transmits or stores such
//! communications.
//!
//! Its state on 2026-12-09: Pub. L. 119-84 and Pub. L. 119-87 moved its
//! sunset to 2026-06-12, when Title VII lapsed, and no reauthorization has
//! passed since. Section 404(b)(1) of the FISA Amendments Act of 2008, Pub.
//! L. 110-261, keeps each order, authorization and directive issued under
//! Title VII in effect until it expires: by secondary sources only, the
//! certifications the court approved in March 2026 run to about 2027-03-17.
//! So an installation is exposed until then, and again whenever Congress
//! reauthorizes it.
//!
//! Its duties fall on providers, never on the installation; what the Quest
//! probes is the installation's exposure, through xmip-core-report-exposure's four
//! exposure requirements, each cited here, and the wire a provider carries
//! it over.

use report::encryption_in_transit::EncryptionInTransit;
use report::{Regulation, Requirement};
use report_exposure::{Exposure, Reach};

/// Section 702 of FISA.
#[derive(Clone, Copy, Debug)]
pub struct Fisa702;

const REQUIREMENTS: &[&dyn Requirement] = &[
    &Exposure {
        reach: Reach::Kept,
        citation: "50 U.S.C. § 1881a(i)(1)(A); § 1881(b)(4)",
    },
    &Exposure {
        reach: Reach::Keys,
        citation: "50 U.S.C. § 1881a(i)(1)(A)",
    },
    &Exposure {
        reach: Reach::Sent,
        citation: "50 U.S.C. § 1881a(a) and (i)(1)(A)",
    },
    &Exposure {
        reach: Reach::Unasked,
        citation: "50 U.S.C. § 1881a(i)(1)(A); § 1881(b)(4)(E)",
    },
    &EncryptionInTransit {
        citation: "50 U.S.C. § 1881a(i)(1)(A); § 1881(b)(4)(D) and (E)",
    },
];

impl Regulation for Fisa702 {
    fn name(&self) -> &'static str {
        "FISA 702"
    }

    fn title(&self) -> &'static str {
        "Section 702 of the Foreign Intelligence Surveillance Act of 1978, 50 U.S.C. § 1881a, \
         as reauthorized by Pub. L. 118-49; lapsed 2026-06-12, its orders and directives in \
         effect until each expires"
    }

    fn requirements(&self) -> &[&dyn Requirement] {
        REQUIREMENTS
    }
}

#[cfg(test)]
mod tests;
