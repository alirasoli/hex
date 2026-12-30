//! TinyASR's language packs and shared model files, pinned to upstream.
//!
//! `tinyasr` recognizes one language per recognizer file (`.tzf`); its built-in
//! `tinylid` language identifier picks the language for Auto. Each pack here is
//! one gzipped `.tzf` from `TelegramMessenger/TinyASR` at [`REVISION`], kept
//! under Hex's models folder as a plain file after verified download.

pub const REPOSITORY: &str = "TelegramMessenger/TinyASR";
pub const REVISION: &str = "0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239";

// Source and licence for the picker's details view.
pub const SOURCE_URL: &str = "https://github.com/dkaraush/tinyasr";

#[derive(Clone, Copy)]
pub struct Asset {
    /// The file as stored (uncompressed) in Hex's models folder.
    pub file: &'static str,
    /// The compressed file in the pinned repository, `models/<file>.gz`.
    pub gz_bytes: u64,
    pub gz_sha256: &'static str,
}

pub struct Pack {
    pub id: &'static str,
    pub asset: Asset,
    /// Language codes the pack's config lists, as `Models::langs` reports them.
    pub languages: &'static [&'static str],
}

pub const SHARED: &[Asset] = &[
    Asset {
        file: "silero_vad.onnx",
        gz_bytes: 1936861,
        gz_sha256: "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13",
    },
    Asset {
        file: "tinylid.bin",
        gz_bytes: 3877996,
        gz_sha256: "40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876",
    },
    Asset {
        file: "tinypar.tpar",
        gz_bytes: 714826,
        gz_sha256: "cc84c450dd4e4fd84932e09f1e4154cced22ce2026a2e949d26ceeca072a4d50",
    },
];

pub const PACKS: &[Pack] = &[
    Pack {
        id: "am",
        asset: Asset {
            file: "am.tzf",
            gz_bytes: 36730123,
            gz_sha256: "51a75b6df8bdc1b1d220015c5a9849499dfe63b8e1c59b7e9d4fa5777f6bb827",
        },
        languages: &["am"],
    },
    Pack {
        id: "ar",
        asset: Asset {
            file: "ar.tzf",
            gz_bytes: 31288180,
            gz_sha256: "ab77dcb6a17fd2b4b0d0ecf1534f6b1147ab28dbabcd6e5a4c4340bdd5eeb4e3",
        },
        languages: &[
            "ar",
            "ar-EG",
            "ar-Levantine",
            "ar-Gulf",
            "ar-IQ",
            "ar-MA",
            "ar-DZ",
            "ar-TN",
            "ar-LY",
            "ar-SD",
            "ar-YE",
            "ar-MR",
        ],
    },
    Pack {
        id: "be",
        asset: Asset {
            file: "be.tzf",
            gz_bytes: 36771925,
            gz_sha256: "550c75a2e67f7d9a8f9a294a30d174ea3d4e6823035ce7905581f034c406f744",
        },
        languages: &["be"],
    },
    Pack {
        id: "bg-sr-hr-bs-sl-mk",
        asset: Asset {
            file: "bg-sr-hr-bs-sl-mk.tzf",
            gz_bytes: 36792910,
            gz_sha256: "5a0818f88129b4ca15a6e5684901329a056661d9b8b8025d69ac8bb242d9d189",
        },
        languages: &["bg", "sr", "sr_latn", "hr", "bs", "sl", "mk"],
    },
    Pack {
        id: "bn",
        asset: Asset {
            file: "bn.tzf",
            gz_bytes: 35834382,
            gz_sha256: "acf676cdf33b97072f83224a5af7af105f1a4d86d7e448b6a4afc5d387cba791",
        },
        languages: &["bn"],
    },
    Pack {
        id: "el",
        asset: Asset {
            file: "el.tzf",
            gz_bytes: 35845004,
            gz_sha256: "d3f8672c1908d2bcc34c92ee33b32ea89deea0c0e94559b923d5b4a7f3cc2361",
        },
        languages: &["el"],
    },
    Pack {
        id: "en-es-it-pt",
        asset: Asset {
            file: "en-es-it-pt.tzf",
            gz_bytes: 32201841,
            gz_sha256: "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20",
        },
        languages: &["en", "es", "it", "pt"],
    },
    Pack {
        id: "en-fa",
        asset: Asset {
            file: "en-fa.tzf",
            gz_bytes: 30111631,
            gz_sha256: "026ec5da9f9eede7619f2c18e1fe2766a389dd6368f998572d2edc7cb9e36411",
        },
        languages: &["en", "fa"],
    },
    Pack {
        id: "en-km",
        asset: Asset {
            file: "en-km.tzf",
            gz_bytes: 30127841,
            gz_sha256: "3c967ecf85208ef859f8610084df306b844f01a82f072aeda1413f960774d590",
        },
        languages: &["en", "km"],
    },
    Pack {
        id: "en-ru-uk",
        asset: Asset {
            file: "en-ru-uk.tzf",
            gz_bytes: 33400935,
            gz_sha256: "5215d4e6c90b9c119f1267862d83833ba5b6ea9c28c5df4ebefe4265e26f2f53",
        },
        languages: &["en", "ru", "uk"],
    },
    Pack {
        id: "fa",
        asset: Asset {
            file: "fa.tzf",
            gz_bytes: 35815690,
            gz_sha256: "88dce8f9af55e337f325834222808017fe5764a35e5a8ac52375b4779808e71f",
        },
        languages: &["fa"],
    },
    Pack {
        id: "fr-de",
        asset: Asset {
            file: "fr-de.tzf",
            gz_bytes: 32274593,
            gz_sha256: "bad824503ae2250abab9004e36e863746e540209e01200a2294314e185a6b226",
        },
        languages: &["fr", "de"],
    },
    Pack {
        id: "gu-bn-pa-si-or-as",
        asset: Asset {
            file: "gu-bn-pa-si-or-as.tzf",
            gz_bytes: 38290793,
            gz_sha256: "5199fb8981ed019731d7baa1b078043607814b9c10ee76f0ef741a4583d9c83d",
        },
        languages: &["gu", "bn", "pa", "si", "or", "as"],
    },
    Pack {
        id: "he",
        asset: Asset {
            file: "he.tzf",
            gz_bytes: 37799563,
            gz_sha256: "dcda824d137c690816796803af6dfccaab82beb3a1d9387e446803b12aa2d365",
        },
        languages: &["he"],
    },
    Pack {
        id: "hi-mr-ur",
        asset: Asset {
            file: "hi-mr-ur.tzf",
            gz_bytes: 31845582,
            gz_sha256: "e3e961db0dfb0fc7508b70015280a1e7aae97d5a458840ca08b7d475e59a94ed",
        },
        languages: &["hi", "hi-Deva", "mr", "mr-Deva", "ur"],
    },
    Pack {
        id: "hu-fi-et",
        asset: Asset {
            file: "hu-fi-et.tzf",
            gz_bytes: 37774766,
            gz_sha256: "1a9748a89206e1dd0d34111d36e9c26e6ce81118da9258287601adcaaebca353",
        },
        languages: &["hu", "fi", "et"],
    },
    Pack {
        id: "id-ms",
        asset: Asset {
            file: "id-ms.tzf",
            gz_bytes: 31307736,
            gz_sha256: "5f4dc3a9a59b4ffbac3dfcef3cbd487c1859cb3967f38c1400e7a85230ae7eac",
        },
        languages: &["id", "ms"],
    },
    Pack {
        id: "ja",
        asset: Asset {
            file: "ja.tzf",
            gz_bytes: 38764152,
            gz_sha256: "a45ae9ceefd835f445129186d305162ee40a2c7603b2c8bd762e4a51cbb303d7",
        },
        languages: &["ja", "ja-Hira", "ja-Kana"],
    },
    Pack {
        id: "ka-hy",
        asset: Asset {
            file: "ka-hy.tzf",
            gz_bytes: 36813389,
            gz_sha256: "28977ea8f4dae34968e1bc8f717dc8c34773fdbad97e5991c4fa369e22e5d73b",
        },
        languages: &["ka", "hy"],
    },
    Pack {
        id: "kk-ky",
        asset: Asset {
            file: "kk-ky.tzf",
            gz_bytes: 37766858,
            gz_sha256: "9af0bc3bb49824d7c5e02a9f81118b19d5d8984af75479a8ab18e8e0ccc7bd12",
        },
        languages: &["kk", "ky"],
    },
    Pack {
        id: "ko",
        asset: Asset {
            file: "ko.tzf",
            gz_bytes: 37771646,
            gz_sha256: "90628502ceb88b0d06f7d47a0d01f2a2c5be7ff5df940050c8a58837396a24f0",
        },
        languages: &["ko"],
    },
    Pack {
        id: "ku",
        asset: Asset {
            file: "ku.tzf",
            gz_bytes: 36787158,
            gz_sha256: "142e1985f19571e75761fecd7d40d27d67f6c21090e4245cdebbb28205b08ae8",
        },
        languages: &["ku-Kurmanji", "ku-Sorani"],
    },
    Pack {
        id: "lt-lv",
        asset: Asset {
            file: "lt-lv.tzf",
            gz_bytes: 36807639,
            gz_sha256: "908d833e27a77289c20ff114b9567e45836d33eb7b79af037df649906b7d6991",
        },
        languages: &["lt", "lv"],
    },
    Pack {
        id: "mn",
        asset: Asset {
            file: "mn.tzf",
            gz_bytes: 36715471,
            gz_sha256: "4ad0c074a4996f2e7de27a96504b5967fb53dc218b1c701c7c7b34d87f50f295",
        },
        languages: &["mn"],
    },
    Pack {
        id: "my",
        asset: Asset {
            file: "my.tzf",
            gz_bytes: 35838550,
            gz_sha256: "d0deec7b8c745e5f66424c3b98e745d300b0c5f881372a040216dfcbdffda7ce",
        },
        languages: &["my"],
    },
    Pack {
        id: "nl-sv-no-da-is-af",
        asset: Asset {
            file: "nl-sv-no-da-is-af.tzf",
            gz_bytes: 38278216,
            gz_sha256: "f3953e13b986071c11fc333ae6d9ca973fc0a67e9364fb5203e4ac7082e8d234",
        },
        languages: &["nl", "sv", "no-Bokmål", "no-Nynorsk", "da", "is", "af"],
    },
    Pack {
        id: "pl-cs-sk",
        asset: Asset {
            file: "pl-cs-sk.tzf",
            gz_bytes: 31813763,
            gz_sha256: "66ecf9a7b787e9dc77e8b1eb56357e38f309101ea8c531825b34961f8da891fd",
        },
        languages: &["pl", "cs", "sk"],
    },
    Pack {
        id: "ro-sq",
        asset: Asset {
            file: "ro-sq.tzf",
            gz_bytes: 36809390,
            gz_sha256: "3ded1e7a2330cf38ebabbf1521d90f91ab6f3c32fbf01be009910fc190546d91",
        },
        languages: &["ro", "sq"],
    },
    Pack {
        id: "ta-te-kn-ml",
        asset: Asset {
            file: "ta-te-kn-ml.tzf",
            gz_bytes: 38749394,
            gz_sha256: "650a602c38c3472f0edc7aed79419fa059dc1b8887dc2e49e2333503add04853",
        },
        languages: &["ta", "te", "kn", "ml"],
    },
    Pack {
        id: "tg",
        asset: Asset {
            file: "tg.tzf",
            gz_bytes: 36742394,
            gz_sha256: "362f72d70df36b7c7dfeb78b440165d2c3035468dcb39eed0997aa371ebe2f69",
        },
        languages: &["tg"],
    },
    Pack {
        id: "th-lo",
        asset: Asset {
            file: "th-lo.tzf",
            gz_bytes: 36804870,
            gz_sha256: "0293cfe94a3a344c308365e348570427d6436f7bcc737da961d69eedc4c2b7d8",
        },
        languages: &["th", "lo"],
    },
    Pack {
        id: "tk",
        asset: Asset {
            file: "tk.tzf",
            gz_bytes: 36778359,
            gz_sha256: "17c8a03f92f6a80f3d20536fea81b685b8fe801f7b2226c767cf0f27fb27c967",
        },
        languages: &["tk"],
    },
    Pack {
        id: "tr-az",
        asset: Asset {
            file: "tr-az.tzf",
            gz_bytes: 31313496,
            gz_sha256: "8c24de3262e4615cb0734a32be7ebf9e48eaddf60d9a9bfd4f95d16bb0691a78",
        },
        languages: &["tr", "az"],
    },
    Pack {
        id: "tt-ba",
        asset: Asset {
            file: "tt-ba.tzf",
            gz_bytes: 37754681,
            gz_sha256: "3417ec872ce7cd9fff0935534a01d788d05b66d5c3e1b6c84f2b46d020442052",
        },
        languages: &["tt", "ba"],
    },
    Pack {
        id: "uz",
        asset: Asset {
            file: "uz.tzf",
            gz_bytes: 34192838,
            gz_sha256: "28593eb4d94907077162a508c3953913e25ee1ae7e1c49888812e86e4a955546",
        },
        languages: &["en", "uz-Latn", "uz-Latin-Russian", "uz-Cyrl"],
    },
    Pack {
        id: "vi",
        asset: Asset {
            file: "vi.tzf",
            gz_bytes: 36794068,
            gz_sha256: "57435cb0ccc03aabd571b15fe550dcb5474f7abc75d4e7f541aaa7d5cf6d25fe",
        },
        languages: &["vi"],
    },
    Pack {
        id: "yue",
        asset: Asset {
            file: "yue.tzf",
            gz_bytes: 39728127,
            gz_sha256: "8e7cce5aed5c546930259bb7f0eb5073b72194c2a403775b5b30e00c32fec29e",
        },
        languages: &["yue"],
    },
    Pack {
        id: "zh",
        asset: Asset {
            file: "zh.tzf",
            gz_bytes: 37248428,
            gz_sha256: "533cd1ccf30fc6f4e0308dfa81f80f0323bacc51a927c1850a24e7a8e176bb59",
        },
        languages: &["zh-Hans", "zh-Hant"],
    },
];

/// The pack Auto downloads when no pack is installed yet.
pub const DEFAULT_PACK: &str = "en-ru-uk";

/// Every language TinyASR recognizes, as Hex language codes.
pub const LANGUAGES: &[&str] = &[
    "am", "ar", "be", "bg", "bn", "bs", "cs", "da", "de", "el", "en", "es", "et", "fa", "fi", "fr",
    "gu", "he", "hi", "hr", "hu", "hy", "id", "is", "it", "ja", "ka", "kk", "km", "kn", "ko", "ku",
    "ky", "lo", "lt", "lv", "mk", "ml", "mn", "mr", "ms", "my", "nl", "nn", "no", "or", "pa", "pl",
    "pt", "ro", "ru", "si", "sk", "sl", "sq", "sr", "sv", "ta", "te", "tg", "th", "tk", "tr", "tt",
    "uk", "ur", "uz", "vi", "yue", "zh", "af", "as", "az", "ba",
];

/// One Hex language's pack and the recognizer code inside it.
pub struct Route {
    pub language: &'static str,
    pub pack: &'static str,
    pub code: &'static str,
}

pub const ROUTES: &[Route] = &[
    Route {
        language: "af",
        pack: "nl-sv-no-da-is-af",
        code: "af",
    },
    Route {
        language: "am",
        pack: "am",
        code: "am",
    },
    Route {
        language: "ar",
        pack: "ar",
        code: "ar",
    },
    Route {
        language: "as",
        pack: "gu-bn-pa-si-or-as",
        code: "as",
    },
    Route {
        language: "az",
        pack: "tr-az",
        code: "az",
    },
    Route {
        language: "ba",
        pack: "tt-ba",
        code: "ba",
    },
    Route {
        language: "be",
        pack: "be",
        code: "be",
    },
    Route {
        language: "bg",
        pack: "bg-sr-hr-bs-sl-mk",
        code: "bg",
    },
    Route {
        language: "bn",
        pack: "bn",
        code: "bn",
    },
    Route {
        language: "bs",
        pack: "bg-sr-hr-bs-sl-mk",
        code: "bs",
    },
    Route {
        language: "cs",
        pack: "pl-cs-sk",
        code: "cs",
    },
    Route {
        language: "da",
        pack: "nl-sv-no-da-is-af",
        code: "da",
    },
    Route {
        language: "de",
        pack: "fr-de",
        code: "de",
    },
    Route {
        language: "el",
        pack: "el",
        code: "el",
    },
    Route {
        language: "en",
        pack: "en-ru-uk",
        code: "en",
    },
    Route {
        language: "es",
        pack: "en-es-it-pt",
        code: "es",
    },
    Route {
        language: "et",
        pack: "hu-fi-et",
        code: "et",
    },
    Route {
        language: "fa",
        pack: "fa",
        code: "fa",
    },
    Route {
        language: "fi",
        pack: "hu-fi-et",
        code: "fi",
    },
    Route {
        language: "fr",
        pack: "fr-de",
        code: "fr",
    },
    Route {
        language: "gu",
        pack: "gu-bn-pa-si-or-as",
        code: "gu",
    },
    Route {
        language: "he",
        pack: "he",
        code: "he",
    },
    Route {
        language: "hi",
        pack: "hi-mr-ur",
        code: "hi",
    },
    Route {
        language: "hr",
        pack: "bg-sr-hr-bs-sl-mk",
        code: "hr",
    },
    Route {
        language: "hu",
        pack: "hu-fi-et",
        code: "hu",
    },
    Route {
        language: "hy",
        pack: "ka-hy",
        code: "hy",
    },
    Route {
        language: "id",
        pack: "id-ms",
        code: "id",
    },
    Route {
        language: "is",
        pack: "nl-sv-no-da-is-af",
        code: "is",
    },
    Route {
        language: "it",
        pack: "en-es-it-pt",
        code: "it",
    },
    Route {
        language: "ja",
        pack: "ja",
        code: "ja",
    },
    Route {
        language: "ka",
        pack: "ka-hy",
        code: "ka",
    },
    Route {
        language: "kk",
        pack: "kk-ky",
        code: "kk",
    },
    Route {
        language: "km",
        pack: "en-km",
        code: "km",
    },
    Route {
        language: "kn",
        pack: "ta-te-kn-ml",
        code: "kn",
    },
    Route {
        language: "ko",
        pack: "ko",
        code: "ko",
    },
    Route {
        language: "ku",
        pack: "ku",
        code: "ku-Kurmanji",
    },
    Route {
        language: "ky",
        pack: "kk-ky",
        code: "ky",
    },
    Route {
        language: "lo",
        pack: "th-lo",
        code: "lo",
    },
    Route {
        language: "lt",
        pack: "lt-lv",
        code: "lt",
    },
    Route {
        language: "lv",
        pack: "lt-lv",
        code: "lv",
    },
    Route {
        language: "mk",
        pack: "bg-sr-hr-bs-sl-mk",
        code: "mk",
    },
    Route {
        language: "ml",
        pack: "ta-te-kn-ml",
        code: "ml",
    },
    Route {
        language: "mn",
        pack: "mn",
        code: "mn",
    },
    Route {
        language: "mr",
        pack: "hi-mr-ur",
        code: "mr",
    },
    Route {
        language: "ms",
        pack: "id-ms",
        code: "ms",
    },
    Route {
        language: "my",
        pack: "my",
        code: "my",
    },
    Route {
        language: "nl",
        pack: "nl-sv-no-da-is-af",
        code: "nl",
    },
    Route {
        language: "nn",
        pack: "nl-sv-no-da-is-af",
        code: "no-Nynorsk",
    },
    Route {
        language: "no",
        pack: "nl-sv-no-da-is-af",
        code: "no-Bokmål",
    },
    Route {
        language: "or",
        pack: "gu-bn-pa-si-or-as",
        code: "or",
    },
    Route {
        language: "pa",
        pack: "gu-bn-pa-si-or-as",
        code: "pa",
    },
    Route {
        language: "pl",
        pack: "pl-cs-sk",
        code: "pl",
    },
    Route {
        language: "pt",
        pack: "en-es-it-pt",
        code: "pt",
    },
    Route {
        language: "ro",
        pack: "ro-sq",
        code: "ro",
    },
    Route {
        language: "ru",
        pack: "en-ru-uk",
        code: "ru",
    },
    Route {
        language: "si",
        pack: "gu-bn-pa-si-or-as",
        code: "si",
    },
    Route {
        language: "sk",
        pack: "pl-cs-sk",
        code: "sk",
    },
    Route {
        language: "sl",
        pack: "bg-sr-hr-bs-sl-mk",
        code: "sl",
    },
    Route {
        language: "sq",
        pack: "ro-sq",
        code: "sq",
    },
    Route {
        language: "sr",
        pack: "bg-sr-hr-bs-sl-mk",
        code: "sr",
    },
    Route {
        language: "sv",
        pack: "nl-sv-no-da-is-af",
        code: "sv",
    },
    Route {
        language: "ta",
        pack: "ta-te-kn-ml",
        code: "ta",
    },
    Route {
        language: "te",
        pack: "ta-te-kn-ml",
        code: "te",
    },
    Route {
        language: "tg",
        pack: "tg",
        code: "tg",
    },
    Route {
        language: "th",
        pack: "th-lo",
        code: "th",
    },
    Route {
        language: "tk",
        pack: "tk",
        code: "tk",
    },
    Route {
        language: "tr",
        pack: "tr-az",
        code: "tr",
    },
    Route {
        language: "tt",
        pack: "tt-ba",
        code: "tt",
    },
    Route {
        language: "uk",
        pack: "en-ru-uk",
        code: "uk",
    },
    Route {
        language: "ur",
        pack: "hi-mr-ur",
        code: "ur",
    },
    Route {
        language: "uz",
        pack: "uz",
        code: "uz-Latn",
    },
    Route {
        language: "vi",
        pack: "vi",
        code: "vi",
    },
    Route {
        language: "yue",
        pack: "yue",
        code: "yue",
    },
    Route {
        language: "zh",
        pack: "zh",
        code: "zh-Hans",
    },
];

pub fn pack(id: &str) -> Option<&'static Pack> {
    PACKS.iter().find(|pack| pack.id == id)
}

pub fn route(language: &str) -> Option<&'static Route> {
    ROUTES.iter().find(|route| route.language == language)
}

/// The Hex language a tinylid or pack code stands for (variants fold to their base).
#[cfg(any(target_os = "macos", test))]
pub fn hex_language(code: &str) -> Option<&'static str> {
    let folded = match code {
        "ar-EG" | "ar-Levantine" | "ar-Gulf" | "ar-IQ" | "ar-MA" | "ar-DZ" | "ar-TN" | "ar-LY"
        | "ar-SD" | "ar-YE" | "ar-MR" => "ar",
        "sr_latn" | "sr-Latn" => "sr",
        "hi-Deva" => "hi",
        "mr-Deva" => "mr",
        "ja-Hira" | "ja-Kana" => "ja",
        "ku-Kurmanji" | "ku-Sorani" | "kmr" | "ckb" => "ku",
        "no-Bokmål" | "nb" => "no",
        "no-Nynorsk" => "nn",
        "uz-Latn" | "uz-Latin-Russian" | "uz-Cyrl" => "uz",
        "zh-Hans" | "zh-Hant" => "zh",
        other => other,
    };
    let base = folded.split(['-', '_']).next().unwrap_or(folded);
    route(base).map(|route| route.language)
}

/// The total compressed download of the shared files plus the largest pack,
/// a static upper bound for picker size labels and progress bars.
pub const MAX_DOWNLOAD_BYTES: u64 = {
    let mut shared = 0;
    let mut i = 0;
    while i < SHARED.len() {
        shared += SHARED[i].gz_bytes;
        i += 1;
    }
    let mut largest = 0;
    let mut j = 0;
    while j < PACKS.len() {
        if PACKS[j].asset.gz_bytes > largest {
            largest = PACKS[j].asset.gz_bytes;
        }
        j += 1;
    }
    shared + largest
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_route_points_at_an_existing_pack_and_code() {
        for entry in ROUTES {
            let pack = pack(entry.pack).expect("route pack exists");
            assert!(
                pack.languages.contains(&entry.code),
                "{} -> {} / {}",
                entry.language,
                entry.pack,
                entry.code
            );
            assert!(LANGUAGES.contains(&entry.language));
        }
        assert_eq!(route("zh").unwrap().code, "zh-Hans");
        assert_eq!(route("en").unwrap().pack, "en-ru-uk");
        assert_eq!(hex_language("ar-EG"), Some("ar"));
        assert_eq!(hex_language("no-Nynorsk"), Some("nn"));
        assert_eq!(hex_language("sr_latn"), Some("sr"));
        assert_eq!(hex_language("zh-Hant"), Some("zh"));
    }

    #[test]
    fn every_published_language_and_pack_round_trips() {
        for language in LANGUAGES {
            let route = route(language).expect("published language has a route");
            assert!(
                pack(route.pack).is_some(),
                "{} routes to missing pack {}",
                language,
                route.pack
            );
        }
        for entry in PACKS {
            assert!(
                !entry.languages.is_empty(),
                "{} lists no languages",
                entry.id
            );
            for code in entry.languages {
                let hex = hex_language(code).expect("pack language maps to a Hex language");
                let route = route(hex).expect("pack language has a route");
                assert!(pack(route.pack).is_some());
                assert!(LANGUAGES.contains(&hex));
            }
        }
        assert!(pack(DEFAULT_PACK).is_some());
        assert_eq!(route("ku").unwrap().code, "ku-Kurmanji");
        assert_eq!(route("no").unwrap().code, "no-Bokmål");
        assert_eq!(route("nn").unwrap().code, "no-Nynorsk");
        assert_eq!(route("sr").unwrap().code, "sr");
        assert_eq!(route("uz").unwrap().code, "uz-Latn");
        assert_eq!(route("en").unwrap().pack, DEFAULT_PACK);
    }

    #[test]
    fn shared_and_pack_files_have_unique_names_and_stable_caps() {
        let mut names = std::collections::BTreeSet::new();
        for asset in SHARED.iter().chain(PACKS.iter().map(|pack| &pack.asset)) {
            assert!(names.insert(asset.file), "{} appears twice", asset.file);
            assert!(asset.gz_bytes > 0);
            assert_eq!(asset.gz_sha256.len(), 64);
            assert!(asset.gz_sha256.bytes().all(|b| b.is_ascii_hexdigit()));
        }
        let mut ids = std::collections::BTreeSet::new();
        for pack in PACKS {
            assert!(ids.insert(pack.id), "{} appears twice", pack.id);
        }
        const { assert!(MAX_DOWNLOAD_BYTES >= 30_000_000) };
    }
}
