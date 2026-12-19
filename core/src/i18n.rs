//! Localized UI copy for every language RustPad supports.
//!
//! Everything a user can read lives in a `Strings` table so adding a language
//! means adding one enum variant and one table, not editing match arms across
//! the app. Templates use `{name}` placeholders.

use serde::{Deserialize, Serialize};

/// UI language supported by RustPad.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    En,
    Ar,
    Es,
    Fr,
    De,
    Pt,
    Ru,
    Hi,
    Ur,
    Fa,
    Zh,
    Ja,
    Ko,
    Tr,
    Id,
}

impl Language {
    /// Detect a supported language from a BCP 47 locale tag (e.g. `"ar-SA"`,
    /// `"pt_BR"`, `"zh-Hans-CN"`). Unsupported locales fall back to English.
    pub fn from_locale(tag: &str) -> Self {
        let lower = tag.trim().to_ascii_lowercase().replace('_', "-");
        let primary = lower.split('-').next().unwrap_or("");
        match primary {
            "ar" => Self::Ar,
            "es" => Self::Es,
            "fr" => Self::Fr,
            "de" => Self::De,
            "pt" => Self::Pt,
            "ru" => Self::Ru,
            "hi" => Self::Hi,
            "ur" => Self::Ur,
            "fa" => Self::Fa,
            "zh" => Self::Zh,
            "ja" => Self::Ja,
            "ko" => Self::Ko,
            "tr" => Self::Tr,
            "id" | "in" => Self::Id,
            _ => Self::En,
        }
    }

    pub fn is_rtl(self) -> bool {
        matches!(self, Self::Ar | Self::Ur | Self::Fa)
    }

    /// The copy table for this language.
    pub fn strings(self) -> &'static Strings {
        match self {
            Self::En => &EN,
            Self::Ar => &AR,
            Self::Es => &ES,
            Self::Fr => &FR,
            Self::De => &DE,
            Self::Pt => &PT,
            Self::Ru => &RU,
            Self::Hi => &HI,
            Self::Ur => &UR,
            Self::Fa => &FA,
            Self::Zh => &ZH,
            Self::Ja => &JA,
            Self::Ko => &KO,
            Self::Tr => &TR,
            Self::Id => &ID,
        }
    }
}

/// All user-visible strings for one language.
pub struct Strings {
    pub header_title: &'static str,
    pub select_label: &'static str,
    pub select_notes_title: &'static str,
    /// Template with an `{n}` placeholder.
    pub selected_count: &'static str,
    /// Template with an `{n}` placeholder.
    pub delete_notes_title: &'static str,
    pub search_placeholder: &'static str,
    pub title_placeholder: &'static str,
    pub body_placeholder: &'static str,
    pub delete_title: &'static str,
    pub delete_body: &'static str,
    pub cancel_label: &'static str,
    pub delete_label: &'static str,
    pub saved: &'static str,
    pub draft: &'static str,
    pub saving: &'static str,
    pub save_failed: &'static str,
    pub empty_no_notes_title: &'static str,
    pub empty_no_notes_body: &'static str,
    pub empty_no_matches_title: &'static str,
    /// Template with a `{query}` placeholder.
    pub no_matches_body: &'static str,
    pub untitled_note: &'static str,
    pub no_additional_text: &'static str,
    pub just_now: &'static str,
    /// Templates with an `{n}` placeholder.
    pub minutes_ago: &'static str,
    pub hours_ago: &'static str,
    pub days_ago: &'static str,
    /// Date templates with `{day}`, `{month}` and `{year}` placeholders.
    pub date_same_year: &'static str,
    pub date_other_year: &'static str,
    pub months: [&'static str; 12],
    /// Templates with an `{n}` placeholder.
    pub word_one: &'static str,
    pub word_other: &'static str,
}

impl Strings {
    /// Fill `{n}` in one of the compact templates.
    pub fn with_count(template: &str, count: usize) -> String {
        template.replace("{n}", &count.to_string())
    }

    /// Fill `{query}` in the "no matches" body.
    pub fn no_matches_body(&self, query: &str) -> String {
        self.no_matches_body.replace("{query}", query)
    }
}

const EN: Strings = Strings {
    header_title: "Notes",
    select_label: "Select",
    select_notes_title: "Select notes",
    selected_count: "{n} selected",
    delete_notes_title: "Delete {n} notes?",
    search_placeholder: "Search",
    title_placeholder: "Title",
    body_placeholder: "Write…",
    delete_title: "Delete note?",
    delete_body: "This can't be undone.",
    cancel_label: "Cancel",
    delete_label: "Delete",
    saved: "Saved",
    draft: "Draft",
    saving: "Saving…",
    save_failed: "Couldn't save — retrying",
    empty_no_notes_title: "No notes",
    empty_no_notes_body: "Tap + to start writing.",
    empty_no_matches_title: "No matches",
    no_matches_body: "Nothing matches \"{query}\".",
    untitled_note: "Untitled note",
    no_additional_text: "No additional text",
    just_now: "Just now",
    minutes_ago: "{n}m ago",
    hours_ago: "{n}h ago",
    days_ago: "{n}d ago",
    date_same_year: "{month} {day}",
    date_other_year: "{month} {day}, {year}",
    months: [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ],
    word_one: "{n} word",
    word_other: "{n} words",
};

const AR: Strings = Strings {
    header_title: "ملاحظات",
    select_label: "تحديد",
    select_notes_title: "تحديد الملاحظات",
    selected_count: "تم تحديد {n}",
    delete_notes_title: "حذف {n} ملاحظات؟",
    search_placeholder: "بحث",
    title_placeholder: "العنوان",
    body_placeholder: "اكتب…",
    delete_title: "حذف الملاحظة؟",
    delete_body: "لا يمكن التراجع عن هذا الإجراء.",
    cancel_label: "إلغاء",
    delete_label: "حذف",
    saved: "تم الحفظ",
    draft: "مسودة",
    saving: "جارٍ الحفظ…",
    save_failed: "تعذّر الحفظ — إعادة المحاولة",
    empty_no_notes_title: "لا توجد ملاحظات",
    empty_no_notes_body: "اضغط على + للبدء بالكتابة.",
    empty_no_matches_title: "لا توجد نتائج",
    no_matches_body: "لا توجد ملاحظات تطابق \"{query}\".",
    untitled_note: "ملاحظة بدون عنوان",
    no_additional_text: "لا يوجد نص إضافي",
    just_now: "الآن",
    minutes_ago: "منذ {n} د",
    hours_ago: "منذ {n} س",
    days_ago: "منذ {n} ي",
    date_same_year: "{day} {month}",
    date_other_year: "{day} {month} {year}",
    months: [
        "يناير", "فبراير", "مارس", "أبريل", "مايو", "يونيو", "يوليو", "أغسطس", "سبتمبر",
        "أكتوبر", "نوفمبر", "ديسمبر",
    ],
    word_one: "{n} كلمة",
    word_other: "{n} كلمات",
};

const ES: Strings = Strings {
    header_title: "Notas",
    select_label: "Seleccionar",
    select_notes_title: "Seleccionar notas",
    selected_count: "{n} seleccionadas",
    delete_notes_title: "¿Eliminar {n} notas?",
    search_placeholder: "Buscar",
    title_placeholder: "Título",
    body_placeholder: "Escribe…",
    delete_title: "¿Eliminar nota?",
    delete_body: "Esta acción no se puede deshacer.",
    cancel_label: "Cancelar",
    delete_label: "Eliminar",
    saved: "Guardado",
    draft: "Borrador",
    saving: "Guardando…",
    save_failed: "No se pudo guardar — reintentando",
    empty_no_notes_title: "No hay notas",
    empty_no_notes_body: "Toca + para empezar a escribir.",
    empty_no_matches_title: "Sin coincidencias",
    no_matches_body: "No hay nada que coincida con «{query}».",
    untitled_note: "Nota sin título",
    no_additional_text: "Sin texto adicional",
    just_now: "Ahora mismo",
    minutes_ago: "hace {n} min",
    hours_ago: "hace {n} h",
    days_ago: "hace {n} d",
    date_same_year: "{day} {month}",
    date_other_year: "{day} {month} {year}",
    months: [
        "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
    ],
    word_one: "{n} palabra",
    word_other: "{n} palabras",
};

const FR: Strings = Strings {
    header_title: "Notes",
    select_label: "Sélectionner",
    select_notes_title: "Sélectionner des notes",
    selected_count: "{n} sélectionné(s)",
    delete_notes_title: "Supprimer {n} notes ?",
    search_placeholder: "Rechercher",
    title_placeholder: "Titre",
    body_placeholder: "Écrire…",
    delete_title: "Supprimer la note ?",
    delete_body: "Cette action est irréversible.",
    cancel_label: "Annuler",
    delete_label: "Supprimer",
    saved: "Enregistré",
    draft: "Brouillon",
    saving: "Enregistrement…",
    save_failed: "Échec de l'enregistrement — nouvelle tentative",
    empty_no_notes_title: "Aucune note",
    empty_no_notes_body: "Appuyez sur + pour commencer à écrire.",
    empty_no_matches_title: "Aucun résultat",
    no_matches_body: "Rien ne correspond à « {query} ».",
    untitled_note: "Note sans titre",
    no_additional_text: "Aucun texte supplémentaire",
    just_now: "À l'instant",
    minutes_ago: "il y a {n} min",
    hours_ago: "il y a {n} h",
    days_ago: "il y a {n} j",
    date_same_year: "{day} {month}",
    date_other_year: "{day} {month} {year}",
    months: [
        "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.",
        "nov.", "déc.",
    ],
    word_one: "{n} mot",
    word_other: "{n} mots",
};

const DE: Strings = Strings {
    header_title: "Notizen",
    select_label: "Auswählen",
    select_notes_title: "Notizen auswählen",
    selected_count: "{n} ausgewählt",
    delete_notes_title: "{n} Notizen löschen?",
    search_placeholder: "Suchen",
    title_placeholder: "Titel",
    body_placeholder: "Schreiben…",
    delete_title: "Notiz löschen?",
    delete_body: "Dies kann nicht rückgängig gemacht werden.",
    cancel_label: "Abbrechen",
    delete_label: "Löschen",
    saved: "Gespeichert",
    draft: "Entwurf",
    saving: "Speichern…",
    save_failed: "Speichern fehlgeschlagen — erneuter Versuch",
    empty_no_notes_title: "Keine Notizen",
    empty_no_notes_body: "Tippe auf +, um zu schreiben.",
    empty_no_matches_title: "Keine Treffer",
    no_matches_body: "Nichts stimmt mit „{query}“ überein.",
    untitled_note: "Unbenannte Notiz",
    no_additional_text: "Kein zusätzlicher Text",
    just_now: "Gerade eben",
    minutes_ago: "vor {n} Min.",
    hours_ago: "vor {n} Std.",
    days_ago: "vor {n} Tg.",
    date_same_year: "{day}. {month}",
    date_other_year: "{day}. {month} {year}",
    months: [
        "Jan", "Feb", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez",
    ],
    word_one: "{n} Wort",
    word_other: "{n} Wörter",
};

const PT: Strings = Strings {
    header_title: "Notas",
    select_label: "Selecionar",
    select_notes_title: "Selecionar notas",
    selected_count: "{n} selecionadas",
    delete_notes_title: "Excluir {n} notas?",
    search_placeholder: "Buscar",
    title_placeholder: "Título",
    body_placeholder: "Escrever…",
    delete_title: "Excluir nota?",
    delete_body: "Isso não pode ser desfeito.",
    cancel_label: "Cancelar",
    delete_label: "Excluir",
    saved: "Salvo",
    draft: "Rascunho",
    saving: "Salvando…",
    save_failed: "Não foi possível salvar — tentando novamente",
    empty_no_notes_title: "Nenhuma nota",
    empty_no_notes_body: "Toque em + para começar a escrever.",
    empty_no_matches_title: "Sem resultados",
    no_matches_body: "Nada corresponde a \"{query}\".",
    untitled_note: "Nota sem título",
    no_additional_text: "Sem texto adicional",
    just_now: "Agora mesmo",
    minutes_ago: "há {n} min",
    hours_ago: "há {n} h",
    days_ago: "há {n} d",
    date_same_year: "{day} {month}",
    date_other_year: "{day} {month} {year}",
    months: [
        "jan", "fev", "mar", "abr", "mai", "jun", "jul", "ago", "set", "out", "nov", "dez",
    ],
    word_one: "{n} palavra",
    word_other: "{n} palavras",
};

const RU: Strings = Strings {
    header_title: "Заметки",
    select_label: "Выбрать",
    select_notes_title: "Выберите заметки",
    selected_count: "Выбрано: {n}",
    delete_notes_title: "Удалить заметки ({n})?",
    search_placeholder: "Поиск",
    title_placeholder: "Заголовок",
    body_placeholder: "Напишите…",
    delete_title: "Удалить заметку?",
    delete_body: "Это действие нельзя отменить.",
    cancel_label: "Отмена",
    delete_label: "Удалить",
    saved: "Сохранено",
    draft: "Черновик",
    saving: "Сохранение…",
    save_failed: "Не удалось сохранить — повторяем попытку",
    empty_no_notes_title: "Заметок нет",
    empty_no_notes_body: "Нажмите +, чтобы начать писать.",
    empty_no_matches_title: "Ничего не найдено",
    no_matches_body: "Ничего не найдено по запросу «{query}».",
    untitled_note: "Заметка без названия",
    no_additional_text: "Нет дополнительного текста",
    just_now: "Только что",
    minutes_ago: "{n} мин назад",
    hours_ago: "{n} ч назад",
    days_ago: "{n} дн. назад",
    date_same_year: "{day} {month}",
    date_other_year: "{day} {month} {year}",
    months: [
        "янв.", "февр.", "мар.", "апр.", "мая", "июня", "июля", "авг.", "сент.", "окт.",
        "нояб.", "дек.",
    ],
    word_one: "{n} слово",
    word_other: "{n} слов",
};

const HI: Strings = Strings {
    header_title: "नोट्स",
    select_label: "चुनें",
    select_notes_title: "नोट्स चुनें",
    selected_count: "{n} चयनित",
    delete_notes_title: "{n} नोट्स हटाएँ?",
    search_placeholder: "खोजें",
    title_placeholder: "शीर्षक",
    body_placeholder: "लिखें…",
    delete_title: "नोट हटाएँ?",
    delete_body: "इसे पूर्ववत नहीं किया जा सकता।",
    cancel_label: "रद्द करें",
    delete_label: "हटाएँ",
    saved: "सहेजा गया",
    draft: "ड्राफ़्ट",
    saving: "सहेजा जा रहा है…",
    save_failed: "सहेजा नहीं जा सका — पुनः प्रयास हो रहा है",
    empty_no_notes_title: "कोई नोट नहीं",
    empty_no_notes_body: "लिखना शुरू करने के लिए + दबाएँ।",
    empty_no_matches_title: "कोई मेल नहीं",
    no_matches_body: "\"{query}\" से कुछ भी मेल नहीं खाता।",
    untitled_note: "बिना शीर्षक वाला नोट",
    no_additional_text: "कोई अतिरिक्त पाठ नहीं",
    just_now: "अभी-अभी",
    minutes_ago: "{n} मिनट पहले",
    hours_ago: "{n} घंटे पहले",
    days_ago: "{n} दिन पहले",
    date_same_year: "{day} {month}",
    date_other_year: "{day} {month} {year}",
    months: [
        "जन॰", "फ़र॰", "मार्च", "अप्रैल", "मई", "जून", "जुल॰", "अग॰", "सित॰", "अक्तू॰",
        "नव॰", "दिस॰",
    ],
    word_one: "{n} शब्द",
    word_other: "{n} शब्द",
};

const UR: Strings = Strings {
    header_title: "نوٹس",
    select_label: "منتخب کریں",
    select_notes_title: "نوٹس منتخب کریں",
    selected_count: "{n} منتخب",
    delete_notes_title: "{n} نوٹس حذف کریں؟",
    search_placeholder: "تلاش کریں",
    title_placeholder: "عنوان",
    body_placeholder: "لکھیں…",
    delete_title: "نوٹ حذف کریں؟",
    delete_body: "اسے واپس نہیں کیا جا سکتا۔",
    cancel_label: "منسوخ کریں",
    delete_label: "حذف کریں",
    saved: "محفوظ ہو گیا",
    draft: "مسودہ",
    saving: "محفوظ ہو رہا ہے…",
    save_failed: "محفوظ نہیں ہو سکا — دوبارہ کوشش کی جا رہی ہے",
    empty_no_notes_title: "کوئی نوٹ نہیں",
    empty_no_notes_body: "لکھنا شروع کرنے کے لیے + دبائیں۔",
    empty_no_matches_title: "کوئی مطابقت نہیں",
    no_matches_body: "\"{query}\" سے کچھ مطابقت نہیں رکھتا۔",
    untitled_note: "بے عنوان نوٹ",
    no_additional_text: "کوئی اضافی متن نہیں",
    just_now: "ابھی",
    minutes_ago: "{n} منٹ پہلے",
    hours_ago: "{n} گھنٹے پہلے",
    days_ago: "{n} دن پہلے",
    date_same_year: "{day} {month}",
    date_other_year: "{day} {month} {year}",
    months: [
        "جنوری", "فروری", "مارچ", "اپریل", "مئی", "جون", "جولائی", "اگست", "ستمبر",
        "اکتوبر", "نومبر", "دسمبر",
    ],
    word_one: "{n} لفظ",
    word_other: "{n} الفاظ",
};

const FA: Strings = Strings {
    header_title: "یادداشت‌ها",
    select_label: "انتخاب",
    select_notes_title: "یادداشت‌ها را انتخاب کنید",
    selected_count: "{n} انتخاب‌شده",
    delete_notes_title: "{n} یادداشت حذف شود؟",
    search_placeholder: "جستجو",
    title_placeholder: "عنوان",
    body_placeholder: "بنویسید…",
    delete_title: "یادداشت حذف شود؟",
    delete_body: "این کار قابل بازگشت نیست.",
    cancel_label: "انصراف",
    delete_label: "حذف",
    saved: "ذخیره شد",
    draft: "پیش‌نویس",
    saving: "در حال ذخیره…",
    save_failed: "ذخیره نشد — تلاش دوباره",
    empty_no_notes_title: "یادداشتی وجود ندارد",
    empty_no_notes_body: "برای شروع نوشتن + را بزنید.",
    empty_no_matches_title: "نتیجه‌ای یافت نشد",
    no_matches_body: "چیزی با «{query}» مطابقت ندارد.",
    untitled_note: "یادداشت بی‌عنوان",
    no_additional_text: "متن اضافی وجود ندارد",
    just_now: "همین حالا",
    minutes_ago: "{n} دقیقه پیش",
    hours_ago: "{n} ساعت پیش",
    days_ago: "{n} روز پیش",
    date_same_year: "{day} {month}",
    date_other_year: "{day} {month} {year}",
    months: [
        "ژانویه", "فوریه", "مارس", "آوریل", "مه", "ژوئن", "ژوئیه", "اوت", "سپتامبر",
        "اکتبر", "نوامبر", "دسامبر",
    ],
    word_one: "{n} واژه",
    word_other: "{n} واژه",
};

const ZH: Strings = Strings {
    header_title: "笔记",
    select_label: "选择",
    select_notes_title: "选择笔记",
    selected_count: "已选择 {n} 项",
    delete_notes_title: "删除 {n} 条笔记？",
    search_placeholder: "搜索",
    title_placeholder: "标题",
    body_placeholder: "写点什么…",
    delete_title: "删除笔记？",
    delete_body: "此操作无法撤销。",
    cancel_label: "取消",
    delete_label: "删除",
    saved: "已保存",
    draft: "草稿",
    saving: "正在保存…",
    save_failed: "无法保存 — 正在重试",
    empty_no_notes_title: "暂无笔记",
    empty_no_notes_body: "点按 + 开始书写。",
    empty_no_matches_title: "没有匹配项",
    no_matches_body: "没有与“{query}”匹配的内容。",
    untitled_note: "无标题笔记",
    no_additional_text: "没有更多内容",
    just_now: "刚刚",
    minutes_ago: "{n} 分钟前",
    hours_ago: "{n} 小时前",
    days_ago: "{n} 天前",
    date_same_year: "{month}{day}日",
    date_other_year: "{year}年{month}{day}日",
    months: [
        "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月",
        "12月",
    ],
    word_one: "{n} 个字",
    word_other: "{n} 个字",
};

const JA: Strings = Strings {
    header_title: "メモ",
    select_label: "選択",
    select_notes_title: "メモを選択",
    selected_count: "{n} 件選択中",
    delete_notes_title: "{n} 件のメモを削除しますか？",
    search_placeholder: "検索",
    title_placeholder: "タイトル",
    body_placeholder: "入力…",
    delete_title: "メモを削除しますか？",
    delete_body: "この操作は元に戻せません。",
    cancel_label: "キャンセル",
    delete_label: "削除",
    saved: "保存済み",
    draft: "下書き",
    saving: "保存中…",
    save_failed: "保存できませんでした — 再試行中",
    empty_no_notes_title: "メモはありません",
    empty_no_notes_body: "＋をタップして書き始めましょう。",
    empty_no_matches_title: "一致するものがありません",
    no_matches_body: "「{query}」に一致するものはありません。",
    untitled_note: "無題のメモ",
    no_additional_text: "追加のテキストはありません",
    just_now: "たった今",
    minutes_ago: "{n} 分前",
    hours_ago: "{n} 時間前",
    days_ago: "{n} 日前",
    date_same_year: "{month}{day}日",
    date_other_year: "{year}年{month}{day}日",
    months: [
        "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月",
        "12月",
    ],
    word_one: "{n} 語",
    word_other: "{n} 語",
};

const KO: Strings = Strings {
    header_title: "메모",
    select_label: "선택",
    select_notes_title: "메모 선택",
    selected_count: "{n}개 선택됨",
    delete_notes_title: "메모 {n}개를 삭제할까요?",
    search_placeholder: "검색",
    title_placeholder: "제목",
    body_placeholder: "입력…",
    delete_title: "메모를 삭제할까요?",
    delete_body: "되돌릴 수 없습니다.",
    cancel_label: "취소",
    delete_label: "삭제",
    saved: "저장됨",
    draft: "초안",
    saving: "저장 중…",
    save_failed: "저장하지 못했습니다 — 다시 시도 중",
    empty_no_notes_title: "메모가 없습니다",
    empty_no_notes_body: "+를 눌러 작성을 시작하세요.",
    empty_no_matches_title: "일치하는 항목 없음",
    no_matches_body: "\"{query}\"와 일치하는 항목이 없습니다.",
    untitled_note: "제목 없는 메모",
    no_additional_text: "추가 텍스트 없음",
    just_now: "방금",
    minutes_ago: "{n}분 전",
    hours_ago: "{n}시간 전",
    days_ago: "{n}일 전",
    date_same_year: "{month} {day}일",
    date_other_year: "{year}년 {month} {day}일",
    months: [
        "1월", "2월", "3월", "4월", "5월", "6월", "7월", "8월", "9월", "10월", "11월",
        "12월",
    ],
    word_one: "{n} 단어",
    word_other: "{n} 단어",
};

const TR: Strings = Strings {
    header_title: "Notlar",
    select_label: "Seç",
    select_notes_title: "Not seç",
    selected_count: "{n} seçildi",
    delete_notes_title: "{n} not silinsin mi?",
    search_placeholder: "Ara",
    title_placeholder: "Başlık",
    body_placeholder: "Yaz…",
    delete_title: "Not silinsin mi?",
    delete_body: "Bu işlem geri alınamaz.",
    cancel_label: "İptal",
    delete_label: "Sil",
    saved: "Kaydedildi",
    draft: "Taslak",
    saving: "Kaydediliyor…",
    save_failed: "Kaydedilemedi — yeniden deneniyor",
    empty_no_notes_title: "Not yok",
    empty_no_notes_body: "Yazmaya başlamak için + simgesine dokun.",
    empty_no_matches_title: "Eşleşme yok",
    no_matches_body: "\"{query}\" ile eşleşen bir şey yok.",
    untitled_note: "Başlıksız not",
    no_additional_text: "Ek metin yok",
    just_now: "Az önce",
    minutes_ago: "{n} dk önce",
    hours_ago: "{n} sa önce",
    days_ago: "{n} gün önce",
    date_same_year: "{day} {month}",
    date_other_year: "{day} {month} {year}",
    months: [
        "Oca", "Şub", "Mar", "Nis", "May", "Haz", "Tem", "Ağu", "Eyl", "Eki", "Kas", "Ara",
    ],
    word_one: "{n} kelime",
    word_other: "{n} kelime",
};

const ID: Strings = Strings {
    header_title: "Catatan",
    select_label: "Pilih",
    select_notes_title: "Pilih catatan",
    selected_count: "{n} dipilih",
    delete_notes_title: "Hapus {n} catatan?",
    search_placeholder: "Cari",
    title_placeholder: "Judul",
    body_placeholder: "Tulis…",
    delete_title: "Hapus catatan?",
    delete_body: "Ini tidak dapat dibatalkan.",
    cancel_label: "Batal",
    delete_label: "Hapus",
    saved: "Tersimpan",
    draft: "Draf",
    saving: "Menyimpan…",
    save_failed: "Gagal menyimpan — mencoba lagi",
    empty_no_notes_title: "Tidak ada catatan",
    empty_no_notes_body: "Ketuk + untuk mulai menulis.",
    empty_no_matches_title: "Tidak ada yang cocok",
    no_matches_body: "Tidak ada yang cocok dengan \"{query}\".",
    untitled_note: "Catatan tanpa judul",
    no_additional_text: "Tidak ada teks tambahan",
    just_now: "Baru saja",
    minutes_ago: "{n} mnt lalu",
    hours_ago: "{n} jam lalu",
    days_ago: "{n} hari lalu",
    date_same_year: "{day} {month}",
    date_other_year: "{day} {month} {year}",
    months: [
        "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
    ],
    word_one: "{n} kata",
    word_other: "{n} kata",
};

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Language; 15] = [
        Language::En,
        Language::Ar,
        Language::Es,
        Language::Fr,
        Language::De,
        Language::Pt,
        Language::Ru,
        Language::Hi,
        Language::Ur,
        Language::Fa,
        Language::Zh,
        Language::Ja,
        Language::Ko,
        Language::Tr,
        Language::Id,
    ];

    #[test]
    fn locale_detection_covers_every_language_and_regions() {
        let cases = [
            ("en", Language::En),
            ("en-GB", Language::En),
            ("ar", Language::Ar),
            ("ar-SA", Language::Ar),
            ("ar_EG", Language::Ar),
            (" AR-MA ", Language::Ar),
            ("es", Language::Es),
            ("es-419", Language::Es),
            ("fr-CA", Language::Fr),
            ("de_AT", Language::De),
            ("pt-BR", Language::Pt),
            ("ru-RU", Language::Ru),
            ("hi-IN", Language::Hi),
            ("ur-PK", Language::Ur),
            ("fa-IR", Language::Fa),
            ("zh", Language::Zh),
            ("zh-Hans-CN", Language::Zh),
            ("zh_TW", Language::Zh),
            ("ja-JP", Language::Ja),
            ("ko-KR", Language::Ko),
            ("tr-TR", Language::Tr),
            ("id-ID", Language::Id),
            ("in", Language::Id),
        ];
        for (tag, want) in cases {
            assert_eq!(Language::from_locale(tag), want, "locale {tag}");
        }
        assert_eq!(Language::from_locale(""), Language::En);
        assert_eq!(Language::from_locale("xx-YY"), Language::En);
    }

    #[test]
    fn rtl_languages_are_flagged() {
        for lang in ALL {
            let expected = matches!(lang, Language::Ar | Language::Ur | Language::Fa);
            assert_eq!(lang.is_rtl(), expected, "{lang:?}");
        }
    }

    #[test]
    fn every_language_has_complete_copy() {
        for lang in ALL {
            let s = lang.strings();
            let fields = [
                s.header_title,
                s.select_label,
                s.select_notes_title,
                s.selected_count,
                s.delete_notes_title,
                s.search_placeholder,
                s.title_placeholder,
                s.body_placeholder,
                s.delete_title,
                s.delete_body,
                s.cancel_label,
                s.delete_label,
                s.saved,
                s.draft,
                s.saving,
                s.save_failed,
                s.empty_no_notes_title,
                s.empty_no_notes_body,
                s.empty_no_matches_title,
                s.no_matches_body,
                s.untitled_note,
                s.no_additional_text,
                s.just_now,
                s.minutes_ago,
                s.hours_ago,
                s.days_ago,
                s.date_same_year,
                s.date_other_year,
                s.word_one,
                s.word_other,
            ];
            for value in fields {
                assert!(!value.trim().is_empty(), "{lang:?} has an empty string");
            }
            for month in s.months {
                assert!(!month.trim().is_empty(), "{lang:?} has an empty month");
            }
            assert!(s.no_matches_body.contains("{query}"), "{lang:?}");
            assert!(s.selected_count.contains("{n}"), "{lang:?}");
            assert!(s.delete_notes_title.contains("{n}"), "{lang:?}");
            assert!(s.minutes_ago.contains("{n}"), "{lang:?}");
            assert!(s.hours_ago.contains("{n}"), "{lang:?}");
            assert!(s.days_ago.contains("{n}"), "{lang:?}");
            assert!(s.date_same_year.contains("{day}"), "{lang:?}");
            assert!(s.date_same_year.contains("{month}"), "{lang:?}");
            assert!(s.date_other_year.contains("{year}"), "{lang:?}");
        }
    }
}
