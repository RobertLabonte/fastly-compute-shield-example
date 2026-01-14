//use crate::config::{DEFAULT_ORIGIN_POP, ORIGIN_POP_HEADER};
//use crate::error::LiveIngestError;
use anyhow::{anyhow, Result};
use fastly::shielding::Shield;
use fastly::{Backend, Error};
use phf::phf_map;

pub fn init(shield_code: String) -> Result<Option<Backend>, Error> {
    let shield = Shield::new(get_shield_code(&shield_code).unwrap_or("ashland-va-us"))
        .map_err(|e| anyhow!("Unable to create shield code: {:?}", e))?;

    if !shield.running_on() {
        // If we're not running on the shield POP, look up the encrypted
        // tunnel to that backend, and try to forward it on.
        let backend = shield
            .encrypted_backend()
            .map_err(|e| anyhow!("Unable to make encrypted backend: {:?}", e))?;
        return Ok(Some(backend));
    }
    Ok(None)
}

static POP_TO_SHIELD_MAP: phf::Map<&'static str, &'static str> = phf_map! {
    "AMS" => "amsterdam-nl",
    "IAD" => "iad-va-us",
    "PDK" => "atlanta-ga-us",
    "AKL" => "auckland-akl",
    "BOG" => "bog-bogota-co",
    "BOS" => "bos-ma-us",
    "BNE" => "brisbane-au",
    "BRU" => "bru-brussels-be",
    "CPT" => "cpt-capetown-za",
    "MAA" => "maa-chennai-in",
    "CHI" => "chi-il-us",
    "CHC" => "chc-christchurch-nz",
    "CPH" => "cph-copenhagen-dk",
    "DFW" => "dallas-tx-us",
    "DEL" => "del-delhi-in",
    "DEN" => "den-co-us",
    "DUB" => "dub-dublin-ie",
    "FRA" => "frankfurt-de",
    "FJR" => "fjr-fujairah-uae",
    "GNV" => "gnv-fl-us",
    "HEL" => "hel-helsinki-fi",
    "HKG" => "hongkong-hk",
    "IAH" => "iah-tx-us",
    "HYD" => "hyd-hyderabad-in",
    "JNB" => "jnb-johannesburg-za",
    "CCU" => "ccu-kolkata-in",
    "LIS" => "lis-lisbon-pt",
    "LCY" => "london_city-uk",
    "LHR" => "london-uk",
    "LON" => "lon-london-uk",
    "BUR" => "bur-ca-us",
    "MAD" => "mad-madrid-es",
    "MAN" => "man-manchester-uk",
    "MRS" => "mrs-marseille-fr",
    "MEL" => "melbourne-au",
    "MIA" => "miami-fl-us",
    "MXP" => "mxp-milan-it",
    "MSP" => "msp-mn-us",
    "YUL" => "yul-montreal-ca",
    "BOM" => "bom-mumbai-in",
    "LGA" => "lga-ny-us",
    "EWR" => "ewr-nj-us",
    "ITM" => "osaka-jp",
    "OSL" => "osl-oslo-no",
    "PAR" => "paris-fr",
    "PER" => "perth-au",
    "PDX" => "pdx-or-us",
    "GIG" => "gig-riodejaneiro-br",
    "SJC" => "sjc-ca-us",
    "GRU" => "gru-saopaulo-br",
    "BFI" => "bfi-wa-us",
    "ICN" => "icn-seoul-kr",
    "QPG" => "qpg-singapore-sg",
    "SOF" => "sof-sofia-bg",
    "BMA" => "stockholm-bma",
    "SYD" => "sydney-au",
    "WSI" => "sydney-au",
    "NRT" => "nrt-tokyo-jp",
    "TYO" => "tyo-tokyo-jp",
    "YYZ" => "yyz-on-ca",
    "VIE" => "vie-vienna-at",
};

pub fn get_shield_code(airport_code: &str) -> Option<&str> {
    if airport_code.contains("-") {
        // If airport_code contains "-", assume it is already a valid shield code
        return Some(airport_code);
    }

    POP_TO_SHIELD_MAP
        .get(airport_code.to_uppercase().as_str())
        .copied()
}
