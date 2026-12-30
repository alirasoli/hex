//! TinyASR's speech-model picker and Labs strings for the one-language
//! tables, kept beside the main tables so those stay under the source cap.

/// French, for the strings in [`super::strings`] and [`super::labs`].
#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[
    ("TinyASR", "TinyASR"),
    ("A small model for 75 languages, downloading only each language's pack", "Un petit modèle pour 75 langues, qui ne télécharge que le paquet de chaque langue"),
    ("{model} needs Labs › TinyASR, so Hex uses {fallback} until you turn it on or choose another model", "{model} nécessite Labs › TinyASR, Hex utilise donc {fallback} jusqu'à ce que vous l'activiez ou choisissiez un autre modèle"),
    ("Offer TinyASR, a small multilingual speech model with on-device language detection, in the speech model list", "Proposez TinyASR, un petit modèle vocal multilingue avec détection de la langue sur l'appareil, dans la liste des modèles vocaux"),
];

/// Brazilian Portuguese, for the strings above.
#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("TinyASR", "TinyASR"),
    ("A small model for 75 languages, downloading only each language's pack", "Um modelo pequeno para 75 idiomas, que baixa apenas o pacote de cada idioma"),
    ("{model} needs Labs › TinyASR, so Hex uses {fallback} until you turn it on or choose another model", "{model} precisa de Labs › TinyASR, então o Hex usa {fallback} até você ativá-lo ou escolher outro modelo"),
    ("Offer TinyASR, a small multilingual speech model with on-device language detection, in the speech model list", "Oferece o TinyASR, um pequeno modelo de voz multilíngue com detecção de idioma no dispositivo, na lista de modelos de voz"),
];

/// Russian, for the strings above.
#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("TinyASR", "TinyASR"),
    ("A small model for 75 languages, downloading only each language's pack", "Небольшая модель для 75 языков, скачивающая только пакет для каждого языка"),
    ("{model} needs Labs › TinyASR, so Hex uses {fallback} until you turn it on or choose another model", "{model} требует Labs › TinyASR, поэтому Hex использует {fallback}, пока вы его не включите или не выберете другую модель"),
    ("Offer TinyASR, a small multilingual speech model with on-device language detection, in the speech model list", "Предлагайте TinyASR, небольшую многоязычную речевую модель с определением языка на устройстве, в списке моделей речи"),
];
