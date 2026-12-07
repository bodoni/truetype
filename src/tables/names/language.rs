//! Languages.

use crate::Result;
use crate::tables::names::platform;

/// A language identifier.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ID {
    #[default]
    Unicode,
    Macintosh(Macintosh),
    Windows(Windows),
    Other(u16),
    #[cfg(feature = "ignore-invalid-language-ids")]
    Invalid(u16),
}

// Reference:
// https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6name.html
choices! {
    /// A Macintosh language.
    pub enum Macintosh(u16) {
        0 => English("en"), // English
        1 => French("fr"), // French
        2 => German("de"), // German
        3 => Italian("it"), // Italian
        4 => Dutch("nl"), // Dutch
        5 => Swedish("sv"), // Swedish
        6 => Spanish("es"), // Spanish
        7 => Danish("da"), // Danish
        8 => Portuguese("pt"), // Portuguese
        9 => Norwegian("no"), // Norwegian
        10 => Hebrew("he"), // Hebrew
        11 => Japanese("ja"), // Japanese
        12 => Arabic("ar"), // Arabic
        13 => Finnish("fi"), // Finnish
        14 => Greek("el"), // Greek
        15 => Icelandic("is"), // Icelandic
        16 => Maltese("mt"), // Maltese
        17 => Turkish("tr"), // Turkish
        18 => Croatian("hr"), // Croatian
        19 => ChineseTraditional("zh-Hant"), // Chinese (Traditional)
        20 => Urdu("ur"), // Urdu
        21 => Hindi("hi"), // Hindi
        22 => Thai("th"), // Thai
        23 => Korean("ko"), // Korean
        24 => Lithuanian("lt"), // Lithuanian
        25 => Polish("pl"), // Polish
        26 => Hungarian("hu"), // Hungarian
        27 => Estonian("et"), // Estonian
        28 => Latvian("lv"), // Latvian
        29 => Sami("se"), // Sami
        30 => Faroese("fo"), // Faroese
        31 => FarsiPersian("fa"), // Farsi/Persian
        32 => Russian("ru"), // Russian
        33 => ChineseSimplified("zh"), // Chinese (Simplified)
        34 => Flemish("nl-BE"), // Flemish
        35 => IrishGaelic("ga"), // Irish Gaelic
        36 => Albanian("sq"), // Albanian
        37 => Romanian("ro"), // Romanian
        38 => Czech("cz"), // Czech
        39 => Slovak("sk"), // Slovak
        40 => Slovenian("si"), // Slovenian
        41 => Yiddish("yi"), // Yiddish
        42 => Serbian("sr"), // Serbian
        43 => Macedonian("mk"), // Macedonian
        44 => Bulgarian("bg"), // Bulgarian
        45 => Ukrainian("uk"), // Ukrainian
        46 => Byelorussian("be"), // Byelorussian
        47 => Uzbek("uz"), // Uzbek
        48 => Kazakh("kk"), // Kazakh
        49 => AzerbaijaniCyrillic("az-Cyrl"), // Azerbaijani (Cyrillic script)
        50 => AzerbaijaniArabic("az-Arab"), // Azerbaijani (Arabic script)
        51 => Armenian("hy"), // Armenian
        52 => Georgian("ka"), // Georgian
        53 => Moldavian("mo"), // Moldavian
        54 => Kirghiz("ky"), // Kirghiz
        55 => Tajiki("tg"), // Tajiki
        56 => Turkmen("tk"), // Turkmen
        57 => MongolianMongolian("mn-CN"), // Mongolian (Mongolian script)
        58 => MongolianCyrillic("mn"), // Mongolian (Cyrillic script)
        59 => Pashto("ps"), // Pashto
        60 => Kurdish("ks"), // Kurdish
        61 => Kashmiri("ku"), // Kashmiri
        62 => Sindhi("sd"), // Sindhi
        63 => Tibetan("bo"), // Tibetan
        64 => Nepali("ne"), // Nepali
        65 => Sanskrit("sa"), // Sanskrit
        66 => Marathi("mr"), // Marathi
        67 => Bengali("bn"), // Bengali
        68 => Assamese("as"), // Assamese
        69 => Gujarati("gu"), // Gujarati
        70 => Punjabi("pa"), // Punjabi
        71 => Oriya("or"), // Oriya
        72 => Malayalam("ml"), // Malayalam
        73 => Kannada("kn"), // Kannada
        74 => Tamil("ta"), // Tamil
        75 => Telugu("te"), // Telugu
        76 => Sinhalese("si"), // Sinhalese
        77 => Burmese("my"), // Burmese
        78 => Khmer("km"), // Khmer
        79 => Lao("lo"), // Lao
        80 => Vietnamese("vi"), // Vietnamese
        81 => Indonesian("id"), // Indonesian
        82 => Tagalog("tl"), // Tagalog
        83 => MalayRoman("ms"), // Malay (Roman script)
        84 => MalayArabic("ms-Arab"), // Malay (Arabic script)
        85 => Amharic("am"), // Amharic
        86 => Tigrinya("ti"), // Tigrinya
        87 => Galla("om"), // Galla
        88 => Somali("so"), // Somali
        89 => Swahili("sw"), // Swahili
        90 => KinyarwandaRuanda("rw"), // Kinyarwanda/Ruanda
        91 => Rundi("rn"), // Rundi
        92 => NyanjaChewa("ny"), // Nyanja/Chewa
        93 => Malagasy("mg"), // Malagasy
        94 => Esperanto("eo"), // Esperanto
        128 => Welsh("cy"), // Welsh
        129 => Basque("eu"), // Basque
        130 => Catalan("ca"), // Catalan
        131 => Latin("la"), // Latin
        132 => Quechua("qu"), // Quechua
        133 => Guarani("gn"), // Guarani
        134 => Aymara("ay"), // Aymara
        135 => Tatar("tt"), // Tatar
        136 => Uighur("ug"), // Uighur
        137 => Dzongkha("dz"), // Dzongkha
        138 => JavaneseRoman("jv"), // Javanese (Roman script)
        139 => SundaneseRoman("su"), // Sundanese (Roman script)
        140 => Galician("gl"), // Galician
        141 => Afrikaans("af"), // Afrikaans
        142 => Breton("br"), // Breton
        143 => Inuktitut("iu"), // Inuktitut
        144 => ScottishGaelic("gd"), // Scottish Gaelic
        145 => ManxGaelic("gv"), // Manx Gaelic
        146 => IrishGaelicDot("ga"), // Irish Gaelic (with dot above)
        147 => Tongan("to"), // Tongan
        148 => GreekPolytonic("el-polyton"), // Greek (polytonic)
        149 => Greenlandic("kl"), // Greenlandic
        150 => AzerbaijaniRoman("az"), // Azerbaijani (Roman script)
    }
}

// Reference:
// https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-lcid/63d3d639-7fd2-4afb-abbe-0d5b5551eef8
choices! {
    /// A Windows language.
    pub enum Windows(u16) {
        0x0436 => AfrikaansSouthAfrica("af-ZA"), // Afrikaans, South Africa
        0x041c => AlbanianAlbania("sq-AL"), // Albanian, Albania
        0x0484 => AlsatianFrance("gsw-FR"), // Alsatian, France
        0x045e => AmharicEthiopia("am-ET"), // Amharic, Ethiopia
        0x1401 => ArabicAlgeria("ar-DZ"), // Arabic, Algeria
        0x3c01 => ArabicBahrain("ar-BH"), // Arabic, Bahrain
        0x0c01 => ArabicEgypt("ar-EG"), // Arabic, Egypt
        0x0801 => ArabicIraq("ar-IQ"), // Arabic, Iraq
        0x2c01 => ArabicJordan("ar-JO"), // Arabic, Jordan
        0x3401 => ArabicKuwait("ar-KW"), // Arabic, Kuwait
        0x3001 => ArabicLebanon("ar-LB"), // Arabic, Lebanon
        0x1001 => ArabicLibya("ar-LY"), // Arabic, Libya
        0x1801 => ArabicMorocco("ar-MA"), // Arabic, Morocco
        0x2001 => ArabicOman("ar-OM"), // Arabic, Oman
        0x4001 => ArabicQatar("ar-QA"), // Arabic, Qatar
        0x0401 => ArabicSaudiArabia("ar-SA"), // Arabic, Saudi Arabia
        0x2801 => ArabicSyria("ar-SY"), // Arabic, Syria
        0x1c01 => ArabicTunisia("ar-TN"), // Arabic, Tunisia
        0x3801 => ArabicUAE("ar-AE"), // Arabic, U.A.E.
        0x2401 => ArabicYemen("ar-YE"), // Arabic, Yemen
        0x042b => ArmenianArmenia("hy-AM"), // Armenian, Armenia
        0x044d => AssameseIndia("as-IN"), // Assamese, India
        0x082c => AzeriCyrillicAzerbaijan("az-Cyrl-AZ"), // Azeri (Cyrillic), Azerbaijan
        0x042c => AzeriLatinAzerbaijan("az-Latn-AZ"), // Azeri (Latin), Azerbaijan
        0x046d => BashkirRussia("ba-RU"), // Bashkir, Russia
        0x042d => BasqueBasque("eu-ES"), // Basque, Basque
        0x0423 => BelarusianBelarus("be-BY"), // Belarusian, Belarus
        0x0845 => BengaliBangladesh("bn-BD"), // Bengali, Bangladesh
        0x0445 => BengaliIndia("bn-IN"), // Bengali, India
        0x201a => BosnianCyrillicBosniaHerzegovina("bs-Cyrl-BA"), // Bosnian (Cyrillic), Bosnia and Herzegovina
        0x141a => BosnianLatinBosniaHerzegovina("bs-Latn-BA"), // Bosnian (Latin), Bosnia and Herzegovina
        0x047e => BretonFrance("br-FR"), // Breton, France
        0x0402 => BulgarianBulgaria("bg-BG"), // Bulgarian, Bulgaria
        0x0403 => CatalanCatalan("ca-ES"), // Catalan, Catalan
        0x0c04 => ChineseHongKongSAR("zh-HK"), // Chinese, Hong Kong S.A.R.
        0x1404 => ChineseMacaoSAR("zh-MO"), // Chinese, Macao S.A.R.
        0x0804 => ChineseChina("zh-CN"), // Chinese, People’s Republic of China
        0x1004 => ChineseSingapore("zh-SG"), // Chinese, Singapore
        0x0404 => ChineseTaiwan("zh-TW"), // Chinese, Taiwan
        0x0483 => CorsicanFrance("co-FR"), // Corsican, France
        0x041a => CroatianCroatia("hr-HR"), // Croatian, Croatia
        0x101a => CroatianLatinBosniaHerzegovina("hr-BA"), // Croatian (Latin), Bosnia and Herzegovina
        0x0405 => CzechCzechRepublic("cs-CZ"), // Czech, Czech Republic
        0x0406 => DanishDenmark("da-DK"), // Danish, Denmark
        0x048c => DariAfghanistan("prs-AF"), // Dari, Afghanistan
        0x0465 => DivehiMaldives("dv-MV"), // Divehi, Maldives
        0x0813 => DutchBelgium("nl-BE"), // Dutch, Belgium
        0x0413 => DutchNetherlands("nl-NL"), // Dutch, Netherlands
        0x0c09 => EnglishAustralia("en-AU"), // English, Australia
        0x2809 => EnglishBelize("en-BZ"), // English, Belize
        0x1009 => EnglishCanada("en-CA"), // English, Canada
        0x2409 => EnglishCaribbean("en-029"), // English, Caribbean
        0x4009 => EnglishIndia("en-IN"), // English, India
        0x1809 => EnglishIreland("en-IE"), // English, Ireland
        0x2009 => EnglishJamaica("en-JM"), // English, Jamaica
        0x4409 => EnglishMalaysia("en-MY"), // English, Malaysia
        0x1409 => EnglishNewZealand("en-NZ"), // English, New Zealand
        0x3409 => EnglishPhilippines("en-PH"), // English, Republic of the Philippines
        0x4809 => EnglishSingapore("en-SG"), // English, Singapore
        0x1c09 => EnglishSouthAfrica("en-ZA"), // English, South Africa
        0x2c09 => EnglishTrinidadTobago("en-TT"), // English, Trinidad and Tobago
        0x0809 => EnglishUnitedKingdom("en-GB"), // English, United Kingdom
        0x0409 => EnglishUnitedStates("en-US"), // English, United States
        0x3009 => EnglishZimbabwe("en-ZW"), // English, Zimbabwe
        0x0425 => EstonianEstonia("et-EE"), // Estonian, Estonia
        0x0438 => FaroeseFaroeIslands("fo-FO"), // Faroese, Faroe Islands
        0x0464 => FilipinoPhilippines("fil-PH"), // Filipino, Philippines
        0x040b => FinnishFinland("fi-FI"), // Finnish, Finland
        0x080c => FrenchBelgium("fr-BE"), // French, Belgium
        0x0c0c => FrenchCanada("fr-CA"), // French, Canada
        0x040c => FrenchFrance("fr-FR"), // French, France
        0x140c => FrenchLuxembourg("fr-LU"), // French, Luxembourg
        0x180c => FrenchMonaco("fr-MC"), // French, Principality of Monaco
        0x100c => FrenchSwitzerland("fr-CH"), // French, Switzerland
        0x0462 => FrisianNetherlands("fy-NL"), // Frisian, Netherlands
        0x0456 => GalicianGalician("gl-ES"), // Galician, Galician
        0x0437 => GeorgianGeorgia("ka-GE"), // Georgian, Georgia
        0x0c07 => GermanAustria("de-AT"), // German, Austria
        0x0407 => GermanGermany("de-DE"), // German, Germany
        0x1407 => GermanLiechtenstein("de-LI"), // German, Liechtenstein
        0x1007 => GermanLuxembourg("de-LU"), // German, Luxembourg
        0x0807 => GermanSwitzerland("de-CH"), // German, Switzerland
        0x0408 => GreekGreece("el-GR"), // Greek, Greece
        0x046f => GreenlandicGreenland("kl-GL"), // Greenlandic, Greenland
        0x0447 => GujaratiIndia("gu-IN"), // Gujarati, India
        0x0468 => HausaLatinNigeria("ha-Latn-NG"), // Hausa (Latin), Nigeria
        0x040d => HebrewIsrael("he-IL"), // Hebrew, Israel
        0x0439 => HindiIndia("hi-IN"), // Hindi, India
        0x040e => HungarianHungary("hu-HU"), // Hungarian, Hungary
        0x040f => IcelandicIceland("is-IS"), // Icelandic, Iceland
        0x0470 => IgboNigeria("ig-NG"), // Igbo, Nigeria
        0x0421 => IndonesianIndonesia("id-ID"), // Indonesian, Indonesia
        0x045d => InuktitutCanada("iu-Cans-CA"), // Inuktitut, Canada
        0x085d => InuktitutLatinCanada("iu-Latn-CA"), // Inuktitut (Latin), Canada
        0x083c => IrishIreland("ga-IE"), // Irish, Ireland
        0x0434 => IsiXhosaSouthAfrica("xh-ZA"), // isiXhosa, South Africa
        0x0435 => IsiZuluSouthAfrica("zu-ZA"), // isiZulu, South Africa
        0x0410 => ItalianItaly("it-IT"), // Italian, Italy
        0x0810 => ItalianSwitzerland("it-CH"), // Italian, Switzerland
        0x0411 => JapaneseJapan("ja-JP"), // Japanese, Japan
        0x044b => KannadaIndia("kn-IN"), // Kannada, India
        0x043f => KazakhKazakhstan("kk-KZ"), // Kazakh, Kazakhstan
        0x0453 => KhmerCambodia("km-KH"), // Khmer, Cambodia
        // TODO: MS-LCID gives `qut-GT`, whose language code was retired from ISO 639-3 and merged
        // into `quc`. Reference: https://iso639-3.sil.org/code/qut
        0x0486 => KicheGuatemala("quc-GT"), // K’iche, Guatemala
        0x0487 => KinyarwandaRwanda("rw-RW"), // Kinyarwanda, Rwanda
        0x0441 => KiswahiliKenya("sw-KE"), // Kiswahili, Kenya
        0x0457 => KonkaniIndia("kok-IN"), // Konkani, India
        0x0412 => KoreanKorea("ko-KR"), // Korean, Korea
        0x0440 => KyrgyzKyrgyzstan("ky-KG"), // Kyrgyz, Kyrgyzstan
        0x0454 => LaoLaoPDR("lo-LA"), // Lao, Lao P.D.R.
        0x0426 => LatvianLatvia("lv-LV"), // Latvian, Latvia
        0x0427 => LithuanianLithuania("lt-LT"), // Lithuanian, Lithuania
        0x082e => LowerSorbianGermany("dsb-DE"), // Lower Sorbian, Germany
        0x046e => LuxembourgishLuxembourg("lb-LU"), // Luxembourgish, Luxembourg
        0x042f => MacedonianNorthMacedonia("mk-MK"), // Macedonian, North Macedonia
        0x083e => MalayBruneiDarussalam("ms-BN"), // Malay, Brunei Darussalam
        0x043e => MalayMalaysia("ms-MY"), // Malay, Malaysia
        0x044c => MalayalamIndia("ml-IN"), // Malayalam, India
        0x043a => MalteseMalta("mt-MT"), // Maltese, Malta
        0x0481 => MaoriNewZealand("mi-NZ"), // Maori, New Zealand
        0x047a => MapudungunChile("arn-CL"), // Mapudungun, Chile
        0x044e => MarathiIndia("mr-IN"), // Marathi, India
        0x047c => MohawkMohawk("moh-CA"), // Mohawk, Mohawk
        0x0450 => MongolianCyrillicMongolia("mn-MN"), // Mongolian (Cyrillic), Mongolia
        0x0850 => MongolianTraditionalChina("mn-Mong-CN"), // Mongolian (Traditional), People’s Republic of China
        0x0461 => NepaliNepal("ne-NP"), // Nepali, Nepal
        0x0414 => NorwegianBokmalNorway("nb-NO"), // Norwegian (Bokmal), Norway
        0x0814 => NorwegianNynorskNorway("nn-NO"), // Norwegian (Nynorsk), Norway
        0x0482 => OccitanFrance("oc-FR"), // Occitan, France
        0x0448 => OdiaformerlyOriyaIndia("or-IN"), // Odia (formerly Oriya), India
        0x0463 => PashtoAfghanistan("ps-AF"), // Pashto, Afghanistan
        0x0415 => PolishPoland("pl-PL"), // Polish, Poland
        0x0416 => PortugueseBrazil("pt-BR"), // Portuguese, Brazil
        0x0816 => PortuguesePortugal("pt-PT"), // Portuguese, Portugal
        0x0446 => PunjabiIndia("pa-IN"), // Punjabi, India
        0x046b => QuechuaBolivia("quz-BO"), // Quechua, Bolivia
        0x086b => QuechuaEcuador("quz-EC"), // Quechua, Ecuador
        0x0c6b => QuechuaPeru("quz-PE"), // Quechua, Peru
        0x0418 => RomanianRomania("ro-RO"), // Romanian, Romania
        0x0417 => RomanshSwitzerland("rm-CH"), // Romansh, Switzerland
        0x0419 => RussianRussia("ru-RU"), // Russian, Russia
        0x243b => SamiInariFinland("smn-FI"), // Sami (Inari), Finland
        0x103b => SamiLuleNorway("smj-NO"), // Sami (Lule), Norway
        0x143b => SamiLuleSweden("smj-SE"), // Sami (Lule), Sweden
        0x0c3b => SamiNorthernFinland("se-FI"), // Sami (Northern), Finland
        0x043b => SamiNorthernNorway("se-NO"), // Sami (Northern), Norway
        0x083b => SamiNorthernSweden("se-SE"), // Sami (Northern), Sweden
        0x203b => SamiSkoltFinland("sms-FI"), // Sami (Skolt), Finland
        0x183b => SamiSouthernNorway("sma-NO"), // Sami (Southern), Norway
        0x1c3b => SamiSouthernSweden("sma-SE"), // Sami (Southern), Sweden
        0x044f => SanskritIndia("sa-IN"), // Sanskrit, India
        0x1c1a => SerbianCyrillicBosniaHerzegovina("sr-Cyrl-BA"), // Serbian (Cyrillic), Bosnia and Herzegovina
        // TODO: MS-LCID gives `sr-Cyrl-CS`, whose region subtag is deprecated, and the region
        // is dropped. Reference: https://www.iana.org/assignments/language-subtag-registry
        0x0c1a => SerbianCyrillicSerbia("sr-Cyrl"), // Serbian (Cyrillic), Serbia
        0x181a => SerbianLatinBosniaHerzegovina("sr-Latn-BA"), // Serbian (Latin), Bosnia and Herzegovina
        // TODO: MS-LCID gives `sr-Latn-CS`, whose region subtag is deprecated, and the region
        // is dropped. Reference: https://www.iana.org/assignments/language-subtag-registry
        0x081a => SerbianLatinSerbia("sr-Latn"), // Serbian (Latin), Serbia
        0x046c => SesothoSaLeboaSouthAfrica("nso-ZA"), // Sesotho sa Leboa, South Africa
        0x0432 => SetswanaSouthAfrica("tn-ZA"), // Setswana, South Africa
        0x045b => SinhalaSriLanka("si-LK"), // Sinhala, Sri Lanka
        0x041b => SlovakSlovakia("sk-SK"), // Slovak, Slovakia
        0x0424 => SlovenianSlovenia("sl-SI"), // Slovenian, Slovenia
        0x2c0a => SpanishArgentina("es-AR"), // Spanish, Argentina
        0x400a => SpanishBolivia("es-BO"), // Spanish, Bolivia
        0x340a => SpanishChile("es-CL"), // Spanish, Chile
        0x240a => SpanishColombia("es-CO"), // Spanish, Colombia
        0x140a => SpanishCostaRica("es-CR"), // Spanish, Costa Rica
        0x1c0a => SpanishDominicanRepublic("es-DO"), // Spanish, Dominican Republic
        0x300a => SpanishEcuador("es-EC"), // Spanish, Ecuador
        0x440a => SpanishElSalvador("es-SV"), // Spanish, El Salvador
        0x100a => SpanishGuatemala("es-GT"), // Spanish, Guatemala
        0x480a => SpanishHonduras("es-HN"), // Spanish, Honduras
        0x080a => SpanishMexico("es-MX"), // Spanish, Mexico
        0x4c0a => SpanishNicaragua("es-NI"), // Spanish, Nicaragua
        0x180a => SpanishPanama("es-PA"), // Spanish, Panama
        0x3c0a => SpanishParaguay("es-PY"), // Spanish, Paraguay
        0x280a => SpanishPeru("es-PE"), // Spanish, Peru
        0x500a => SpanishPuertoRico("es-PR"), // Spanish, Puerto Rico
        0x0c0a => SpanishModernSpain("es-ES"), // Spanish (Modern Sort), Spain
        // TODO: MS-LCID gives `es-ES_tradnl`, which is not valid BCP 47, and the
        // traditional collation is expressed with an extension instead. Reference:
        // https://github.com/unicode-org/cldr/blob/main/common/bcp47/collation.xml
        0x040a => SpanishTraditionalSpain("es-ES-u-co-trad"), // Spanish (Traditional Sort), Spain
        0x540a => SpanishUnitedStates("es-US"), // Spanish, United States
        0x380a => SpanishUruguay("es-UY"), // Spanish, Uruguay
        0x200a => SpanishVenezuela("es-VE"), // Spanish, Venezuela
        0x081d => SwedishFinland("sv-FI"), // Swedish, Finland
        0x041d => SwedishSweden("sv-SE"), // Swedish, Sweden
        0x045a => SyriacSyria("syr-SY"), // Syriac, Syria
        0x0428 => TajikCyrillicTajikistan("tg-Cyrl-TJ"), // Tajik (Cyrillic), Tajikistan
        0x085f => TamazightLatinAlgeria("tzm-Latn-DZ"), // Tamazight (Latin), Algeria
        0x0449 => TamilIndia("ta-IN"), // Tamil, India
        0x0444 => TatarRussia("tt-RU"), // Tatar, Russia
        0x044a => TeluguIndia("te-IN"), // Telugu, India
        0x041e => ThaiThailand("th-TH"), // Thai, Thailand
        0x0451 => TibetanPRC("bo-CN"), // Tibetan, PRC
        0x041f => TurkishTurkey("tr-TR"), // Turkish, Turkey
        0x0442 => TurkmenTurkmenistan("tk-TM"), // Turkmen, Turkmenistan
        0x0480 => UighurPRC("ug-CN"), // Uighur, PRC
        0x0422 => UkrainianUkraine("uk-UA"), // Ukrainian, Ukraine
        0x042e => UpperSorbianGermany("hsb-DE"), // Upper Sorbian, Germany
        0x0420 => UrduIslamicPakistan("ur-PK"), // Urdu, Islamic Republic of Pakistan
        0x0843 => UzbekCyrillicUzbekistan("uz-Cyrl-UZ"), // Uzbek (Cyrillic), Uzbekistan
        0x0443 => UzbekLatinUzbekistan("uz-Latn-UZ"), // Uzbek (Latin), Uzbekistan
        0x042a => VietnameseVietnam("vi-VN"), // Vietnamese, Vietnam
        0x0452 => WelshUnitedKingdom("cy-GB"), // Welsh, United Kingdom
        0x0488 => WolofSenegal("wo-SN"), // Wolof, Senegal
        0x0485 => YakutRussia("sah-RU"), // Yakut, Russia
        0x0478 => YiPRC("ii-CN"), // Yi, PRC
        0x046a => YorubaNigeria("yo-NG"), // Yoruba, Nigeria
    }
}

table! {
    /// A language tag.
    #[derive(Copy)]
    pub struct Tag { // LangTagRecord
        size: u16,   // length
        offset: u16, // langTagOffset
    }
}

impl ID {
    /// Return the IETF-BCP-47 language tag.
    pub fn tag<'l, T>(&self, language_tags: &'l [Option<T>]) -> Option<&'l str>
    where
        T: AsRef<str>,
    {
        match self {
            Self::Unicode => None,
            Self::Macintosh(value) => Some(<&'static str>::from(*value)),
            Self::Windows(value) => Some(<&'static str>::from(*value)),
            Self::Other(value) => match language_tags.get(*value as usize) {
                Some(Some(value)) => Some(value.as_ref()),
                _ => None,
            },
            #[cfg(feature = "ignore-invalid-language-ids")]
            Self::Invalid(_) => None,
        }
    }
}

impl crate::walue::Read<platform::ID> for ID {
    fn read<T: crate::tape::Read>(tape: &mut T, platform_id: platform::ID) -> Result<Self> {
        match (platform_id, tape.take::<u16>()?) {
            (platform::ID::Unicode, _) => Ok(Self::Unicode),
            (platform::ID::Macintosh, value) if value < 0x8000 => match value.try_into() {
                Ok(value) => Ok(Self::Macintosh(value)),
                #[cfg(feature = "ignore-invalid-language-ids")]
                Err(_) => Ok(Self::Invalid(value)),
                #[cfg(not(feature = "ignore-invalid-language-ids"))]
                Err(error) => Err(error),
            },
            (platform::ID::Windows, value) if value < 0x8000 => match value.try_into() {
                Ok(value) => Ok(Self::Windows(value)),
                #[cfg(feature = "ignore-invalid-language-ids")]
                Err(_) => Ok(Self::Invalid(value)),
                #[cfg(not(feature = "ignore-invalid-language-ids"))]
                Err(error) => Err(error),
            },
            (_, value) => Ok(Self::Other(value - 0x8000)),
        }
    }
}

impl crate::value::Write for ID {
    #[inline]
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> Result<()> {
        tape.give(&u16::from(*self))
    }
}

graph! { @write ID }

impl From<ID> for u16 {
    fn from(value: ID) -> Self {
        match value {
            ID::Unicode => 0,
            ID::Macintosh(value) => value.into(),
            ID::Windows(value) => value.into(),
            ID::Other(value) => value + 0x8000,
            #[cfg(feature = "ignore-invalid-language-ids")]
            ID::Invalid(value) => value,
        }
    }
}
