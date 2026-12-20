use viewer_core::{
    Language, SamplingFilter, ThemeMode, TransparencyBackdrop, WheelBehavior,
};

/// Resolved concrete UI language (never `Auto`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveLang {
    En,
    Ru,
    De,
    Es,
    Fr,
}

impl ActiveLang {
    pub fn resolve(pref: Language, system_lang: Language) -> Self {
        let concrete = match pref {
            Language::Auto => system_lang,
            other => other,
        };
        match concrete {
            Language::Russian => Self::Ru,
            Language::German => Self::De,
            Language::Spanish => Self::Es,
            Language::French => Self::Fr,
            Language::English | Language::Auto => Self::En,
        }
    }
}

/// Complete localized string table for a resolved UI language.
#[derive(Debug, Clone, Copy)]
pub struct Strings {
    pub lang: ActiveLang,
}

impl Strings {
    pub fn new(lang: ActiveLang) -> Self {
        Self { lang }
    }

    pub fn open_tooltip(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Открыть изображение (O) · Перетащите файл сюда",
            ActiveLang::De => "Bild öffnen (O) · Datei hierher ziehen",
            ActiveLang::Es => "Abrir imagen (O) · Arrastra un archivo aquí",
            ActiveLang::Fr => "Ouvrir une image (O) · Glissez un fichier ici",
            ActiveLang::En => "Open image (O) · Drag & drop any file here",
        }
    }

    pub fn tip_zoom_out(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Уменьшить (-)",
            ActiveLang::De => "Verkleinern (-)",
            ActiveLang::Es => "Alejar (-)",
            ActiveLang::Fr => "Dézoomer (-)",
            ActiveLang::En => "Zoom out (-)",
        }
    }

    pub fn tip_zoom_in(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Увеличить (+)",
            ActiveLang::De => "Vergrößern (+)",
            ActiveLang::Es => "Acercar (+)",
            ActiveLang::Fr => "Zoomer (+)",
            ActiveLang::En => "Zoom in (+)",
        }
    }

    pub fn tip_zoom_toggle(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Переключить Вписать / 100% (0 / 1)",
            ActiveLang::De => "Einpassen / 100% umschalten (0 / 1)",
            ActiveLang::Es => "Alternar Ajustar / 100% (0 / 1)",
            ActiveLang::Fr => "Basculer Ajuster / 100% (0 / 1)",
            ActiveLang::En => "Toggle Fit / 100% actual size (0 / 1)",
        }
    }

    pub fn tip_fit(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Вписать в окно (0)",
            ActiveLang::De => "An Fenster anpassen (0)",
            ActiveLang::Es => "Ajustar a la ventana (0)",
            ActiveLang::Fr => "Ajuster à la fenêtre (0)",
            ActiveLang::En => "Fit to window (0)",
        }
    }

    pub fn tip_rotate(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Повернуть на 90° (]) · Shift-клик влево",
            ActiveLang::De => "Um 90° drehen (]) · Shift-Klick links",
            ActiveLang::Es => "Girar 90° (]) · Shift-clic izquierda",
            ActiveLang::Fr => "Pivoter de 90° (]) · Maj-clic à gauche",
            ActiveLang::En => "Rotate 90° (]) · Shift-click left",
        }
    }

    pub fn tip_copy(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Копировать изображение (Ctrl+C)",
            ActiveLang::De => "Bild kopieren (Ctrl+C)",
            ActiveLang::Es => "Copiar imagen (Ctrl+C)",
            ActiveLang::Fr => "Copier l'image (Ctrl+C)",
            ActiveLang::En => "Copy image (Ctrl+C)",
        }
    }

    pub fn tip_crop(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Обрезка и экспорт копии (E)",
            ActiveLang::De => "Zuschneiden & exportieren (E)",
            ActiveLang::Es => "Recortar y exportar copia (E)",
            ActiveLang::Fr => "Rogner et exporter (E)",
            ActiveLang::En => "Crop & export copy (E)",
        }
    }

    pub fn tip_info(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сведения и гистограмма (I)",
            ActiveLang::De => "Details & Histogramm (I)",
            ActiveLang::Es => "Detalles e histograma (I)",
            ActiveLang::Fr => "Détails et histogramme (I)",
            ActiveLang::En => "Details & Histogram (I)",
        }
    }

    pub fn tip_filmstrip(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Лента миниатюр (B)",
            ActiveLang::De => "Miniaturleiste (B)",
            ActiveLang::Es => "Tira de miniaturas (B)",
            ActiveLang::Fr => "Bande de miniatures (B)",
            ActiveLang::En => "Toggle filmstrip (B)",
        }
    }

    pub fn tip_fullscreen(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Полный экран (F / F11)",
            ActiveLang::De => "Vollbild (F / F11)",
            ActiveLang::Es => "Pantalla completa (F / F11)",
            ActiveLang::Fr => "Plein écran (F / F11)",
            ActiveLang::En => "Fullscreen (F / F11)",
        }
    }

    pub fn tip_more(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Ещё действия, настройки и клавиши",
            ActiveLang::De => "Weitere Aktionen & Einstellungen",
            ActiveLang::Es => "Más acciones y ajustes",
            ActiveLang::Fr => "Plus d'actions et paramètres",
            ActiveLang::En => "More actions, Settings & Shortcuts",
        }
    }

    pub fn tip_prev(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Предыдущее изображение (←)",
            ActiveLang::De => "Vorheriges Bild (←)",
            ActiveLang::Es => "Imagen anterior (←)",
            ActiveLang::Fr => "Image précédente (←)",
            ActiveLang::En => "Previous image (←)",
        }
    }

    pub fn tip_next(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Следующее изображение (→)",
            ActiveLang::De => "Nächstes Bild (→)",
            ActiveLang::Es => "Imagen siguiente (→)",
            ActiveLang::Fr => "Image suivante (→)",
            ActiveLang::En => "Next image (→)",
        }
    }

    // --- Menus ---
    pub fn menu_open(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Открыть изображение…",
            ActiveLang::De => "Bild öffnen…",
            ActiveLang::Es => "Abrir imagen…",
            ActiveLang::Fr => "Ouvrir une image…",
            ActiveLang::En => "Open Image…",
        }
    }

    pub fn menu_copy_image(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Копировать изображение",
            ActiveLang::De => "Bild kopieren",
            ActiveLang::Es => "Copiar imagen",
            ActiveLang::Fr => "Copier l'image",
            ActiveLang::En => "Copy Image",
        }
    }

    pub fn menu_copy_path(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Копировать путь к файлу",
            ActiveLang::De => "Dateipfad kopieren",
            ActiveLang::Es => "Copiar ruta del archivo",
            ActiveLang::Fr => "Copier le chemin",
            ActiveLang::En => "Copy File Path",
        }
    }

    pub fn menu_explorer(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Показать в Проводнике",
            ActiveLang::De => "Im Explorer anzeigen",
            ActiveLang::Es => "Mostrar en el Explorador",
            ActiveLang::Fr => "Afficher dans l'Explorateur",
            ActiveLang::En => "Reveal in Explorer",
        }
    }

    pub fn menu_fit(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Вписать в окно",
            ActiveLang::De => "An Fenster anpassen",
            ActiveLang::Es => "Ajustar a la ventana",
            ActiveLang::Fr => "Ajuster à la fenêtre",
            ActiveLang::En => "Fit to Window",
        }
    }

    pub fn menu_actual_size(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Оригинальный размер (1:1)",
            ActiveLang::De => "Originalgröße (1:1)",
            ActiveLang::Es => "Tamaño real (1:1)",
            ActiveLang::Fr => "Taille réelle (1:1)",
            ActiveLang::En => "Actual Size (1:1)",
        }
    }

    pub fn menu_rotate_cw(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Повернуть вправо 90°",
            ActiveLang::De => "90° rechts drehen",
            ActiveLang::Es => "Girar 90° derecha",
            ActiveLang::Fr => "Pivoter 90° droite",
            ActiveLang::En => "Rotate Right 90°",
        }
    }

    pub fn menu_rotate_ccw(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Повернуть влево 90°",
            ActiveLang::De => "90° links drehen",
            ActiveLang::Es => "Girar 90° izquierda",
            ActiveLang::Fr => "Pivoter 90° gauche",
            ActiveLang::En => "Rotate Left 90°",
        }
    }

    pub fn menu_flip_h(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Отразить по горизонтали",
            ActiveLang::De => "Horizontal spiegeln",
            ActiveLang::Es => "Voltear horizontal",
            ActiveLang::Fr => "Miroir horizontal",
            ActiveLang::En => "Flip Horizontal",
        }
    }

    pub fn menu_flip_v(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Отразить по вертикали",
            ActiveLang::De => "Vertikal spiegeln",
            ActiveLang::Es => "Voltear vertical",
            ActiveLang::Fr => "Miroir vertical",
            ActiveLang::En => "Flip Vertical",
        }
    }

    pub fn menu_export(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Обрезка и экспорт…",
            ActiveLang::De => "Zuschneiden & Export…",
            ActiveLang::Es => "Recortar y exportar…",
            ActiveLang::Fr => "Rogner et exporter…",
            ActiveLang::En => "Crop & Export Copy…",
        }
    }

    pub fn menu_rename(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Переименовать файл…",
            ActiveLang::De => "Datei umbenennen…",
            ActiveLang::Es => "Renombrar archivo…",
            ActiveLang::Fr => "Renommer le fichier…",
            ActiveLang::En => "Rename File…",
        }
    }

    pub fn menu_trash(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Переместить в Корзину",
            ActiveLang::De => "In den Papierkorb",
            ActiveLang::Es => "Mover a la Papelera",
            ActiveLang::Fr => "Mettre à la Corbeille",
            ActiveLang::En => "Move to Recycle Bin",
        }
    }

    pub fn menu_settings(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Настройки…",
            ActiveLang::De => "Einstellungen…",
            ActiveLang::Es => "Ajustes…",
            ActiveLang::Fr => "Paramètres…",
            ActiveLang::En => "Settings…",
        }
    }

    pub fn menu_shortcuts(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Горячие клавиши",
            ActiveLang::De => "Tastenkürzel",
            ActiveLang::Es => "Atajos de teclado",
            ActiveLang::Fr => "Raccourcis clavier",
            ActiveLang::En => "Keyboard Shortcuts",
        }
    }

    // --- Inspector ---
    pub fn details_title(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сведения",
            ActiveLang::De => "Details",
            ActiveLang::Es => "Detalles",
            ActiveLang::Fr => "Détails",
            ActiveLang::En => "Details",
        }
    }

    pub fn histogram(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Гистограмма",
            ActiveLang::De => "Histogramm",
            ActiveLang::Es => "Histograma",
            ActiveLang::Fr => "Histogramme",
            ActiveLang::En => "Histogram",
        }
    }

    pub fn sec_image(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Изображение",
            ActiveLang::De => "Bild",
            ActiveLang::Es => "Imagen",
            ActiveLang::Fr => "Image",
            ActiveLang::En => "Image",
        }
    }

    pub fn row_dimensions(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Разрешение",
            ActiveLang::De => "Abmessungen",
            ActiveLang::Es => "Dimensiones",
            ActiveLang::Fr => "Dimensions",
            ActiveLang::En => "Dimensions",
        }
    }

    pub fn row_size(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Размер",
            ActiveLang::De => "Größe",
            ActiveLang::Es => "Tamaño",
            ActiveLang::Fr => "Taille",
            ActiveLang::En => "Size",
        }
    }

    pub fn row_color(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Профиль",
            ActiveLang::De => "Farbraum",
            ActiveLang::Es => "Color",
            ActiveLang::Fr => "Couleur",
            ActiveLang::En => "Color",
        }
    }

    pub fn row_camera(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Камера",
            ActiveLang::De => "Kamera",
            ActiveLang::Es => "Cámara",
            ActiveLang::Fr => "Appareil",
            ActiveLang::En => "Camera",
        }
    }

    pub fn row_lens(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Объектив",
            ActiveLang::De => "Objektiv",
            ActiveLang::Es => "Objetivo",
            ActiveLang::Fr => "Objectif",
            ActiveLang::En => "Lens",
        }
    }

    pub fn row_exposure(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Экспозиция",
            ActiveLang::De => "Belichtung",
            ActiveLang::Es => "Exposición",
            ActiveLang::Fr => "Exposition",
            ActiveLang::En => "Exposure",
        }
    }

    pub fn row_date(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Дата",
            ActiveLang::De => "Datum",
            ActiveLang::Es => "Fecha",
            ActiveLang::Fr => "Date",
            ActiveLang::En => "Date",
        }
    }

    pub fn no_exif(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Нет EXIF-данных камеры",
            ActiveLang::De => "Keine Kamera-EXIF-Daten",
            ActiveLang::Es => "Sin metadatos EXIF",
            ActiveLang::Fr => "Aucune donnée EXIF",
            ActiveLang::En => "No camera EXIF tags",
        }
    }

    pub fn sec_engine(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Графика и система",
            ActiveLang::De => "Grafik & System",
            ActiveLang::Es => "Gráficos y sistema",
            ActiveLang::Fr => "Graphismes et système",
            ActiveLang::En => "Graphics & System",
        }
    }

    pub fn sec_exif(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Камера и EXIF",
            ActiveLang::De => "Kamera & EXIF",
            ActiveLang::Es => "Cámara y EXIF",
            ActiveLang::Fr => "Appareil et EXIF",
            ActiveLang::En => "Camera & EXIF",
        }
    }

    pub fn sec_palette(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Основные цвета",
            ActiveLang::De => "Farbpalette",
            ActiveLang::Es => "Paleta principal",
            ActiveLang::Fr => "Palette principale",
            ActiveLang::En => "Color Palette",
        }
    }

    pub fn row_engine(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Движок",
            ActiveLang::De => "Engine",
            ActiveLang::Es => "Motor",
            ActiveLang::Fr => "Moteur",
            ActiveLang::En => "Engine",
        }
    }

    pub fn row_gpu(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Видеокарта",
            ActiveLang::De => "Grafikkarte",
            ActiveLang::Es => "GPU",
            ActiveLang::Fr => "GPU",
            ActiveLang::En => "GPU",
        }
    }

    pub fn row_file(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Файл",
            ActiveLang::De => "Datei",
            ActiveLang::Es => "Archivo",
            ActiveLang::Fr => "Fichier",
            ActiveLang::En => "File",
        }
    }

    pub fn row_folder(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Папка",
            ActiveLang::De => "Ordner",
            ActiveLang::Es => "Carpeta",
            ActiveLang::Fr => "Dossier",
            ActiveLang::En => "Folder",
        }
    }

    pub fn row_aspect(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Пропорции",
            ActiveLang::De => "Seitenverhältnis",
            ActiveLang::Es => "Proporción",
            ActiveLang::Fr => "Format",
            ActiveLang::En => "Aspect Ratio",
        }
    }

    pub fn row_bit_depth(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Цветность",
            ActiveLang::De => "Farbtiefe",
            ActiveLang::Es => "Profundidad",
            ActiveLang::Fr => "Profondeur",
            ActiveLang::En => "Color Depth",
        }
    }

    pub fn row_alpha(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Прозрачность",
            ActiveLang::De => "Transparenz",
            ActiveLang::Es => "Transparencia",
            ActiveLang::Fr => "Transparence",
            ActiveLang::En => "Transparency",
        }
    }

    pub fn alpha_yes(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Есть (альфа)",
            ActiveLang::De => "Ja (Alpha)",
            ActiveLang::Es => "Sí (alfa)",
            ActiveLang::Fr => "Oui (alpha)",
            ActiveLang::En => "Yes (Alpha)",
        }
    }

    pub fn alpha_no(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Нет",
            ActiveLang::De => "Keine",
            ActiveLang::Es => "No",
            ActiveLang::Fr => "Non",
            ActiveLang::En => "Opaque",
        }
    }

    pub fn row_modified(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Изменён",
            ActiveLang::De => "Geändert",
            ActiveLang::Es => "Modificado",
            ActiveLang::Fr => "Modifié",
            ActiveLang::En => "Modified",
        }
    }

    pub fn row_animation(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Анимация",
            ActiveLang::De => "Animation",
            ActiveLang::Es => "Animación",
            ActiveLang::Fr => "Animation",
            ActiveLang::En => "Animation",
        }
    }

    pub fn row_orientation(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Ориентация",
            ActiveLang::De => "Ausrichtung",
            ActiveLang::Es => "Orientación",
            ActiveLang::Fr => "Orientation",
            ActiveLang::En => "Orientation",
        }
    }

    pub fn row_software(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Программа",
            ActiveLang::De => "Software",
            ActiveLang::Es => "Software",
            ActiveLang::Fr => "Logiciel",
            ActiveLang::En => "Software",
        }
    }

    pub fn row_brightness(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Ср. яркость",
            ActiveLang::De => "Helligkeit",
            ActiveLang::Es => "Brillo medio",
            ActiveLang::Fr => "Luminosité",
            ActiveLang::En => "Brightness",
        }
    }

    pub fn tip_copy_hex(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Нажмите, чтобы скопировать HEX",
            ActiveLang::De => "Klicken zum Kopieren des HEX-Codes",
            ActiveLang::Es => "Haz clic para copiar HEX",
            ActiveLang::Fr => "Cliquer pour copier le code HEX",
            ActiveLang::En => "Click to copy HEX color",
        }
    }

    pub fn toast_hex_copied(self, hex: &str) -> String {
        match self.lang {
            ActiveLang::Ru => format!("Скопирован цвет {hex}"),
            ActiveLang::De => format!("Farbe {hex} kopiert"),
            ActiveLang::Es => format!("Color {hex} copiado"),
            ActiveLang::Fr => format!("Couleur {hex} copiée"),
            ActiveLang::En => format!("Copied color {hex}"),
        }
    }

    pub fn format_color_profile(self, raw: &str) -> String {
        match (self.lang, raw) {
            (ActiveLang::Ru, "sRGB (default)") => "sRGB (стандарт)".to_owned(),
            (ActiveLang::Ru, "sRGB (Vector SVG)") => "sRGB (вектор SVG)".to_owned(),
            (ActiveLang::Ru, "sRGB (Animated WebP)") => "sRGB (анимация WebP)".to_owned(),
            (ActiveLang::De, "sRGB (default)") => "sRGB (Standard)".to_owned(),
            (ActiveLang::Es, "sRGB (default)") => "sRGB (estándar)".to_owned(),
            (ActiveLang::Fr, "sRGB (default)") => "sRGB (par défaut)".to_owned(),
            _ => raw.to_owned(),
        }
    }

    pub fn row_filter(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Фильтр",
            ActiveLang::De => "Filter",
            ActiveLang::Es => "Filtro",
            ActiveLang::Fr => "Filtre",
            ActiveLang::En => "Filter",
        }
    }

    pub fn row_cache(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Кэш",
            ActiveLang::De => "Cache",
            ActiveLang::Es => "Caché",
            ActiveLang::Fr => "Cache",
            ActiveLang::En => "Cache",
        }
    }

    pub fn btn_copy_path(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Путь",
            ActiveLang::De => "Pfad",
            ActiveLang::Es => "Ruta",
            ActiveLang::Fr => "Chemin",
            ActiveLang::En => "Copy Path",
        }
    }

    pub fn btn_explorer(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Проводник",
            ActiveLang::De => "Explorer",
            ActiveLang::Es => "Explorador",
            ActiveLang::Fr => "Explorateur",
            ActiveLang::En => "Explorer",
        }
    }

    pub fn btn_rename(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Имя",
            ActiveLang::De => "Umbenennen",
            ActiveLang::Es => "Renombrar",
            ActiveLang::Fr => "Renommer",
            ActiveLang::En => "Rename",
        }
    }

    // --- Settings & Modals ---
    pub fn settings_subtitle(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Настройки интерфейса, зума и системы",
            ActiveLang::De => "Einstellungen & Windows-Integration",
            ActiveLang::Es => "Preferencias e integración con Windows",
            ActiveLang::Fr => "Préférences et intégration Windows",
            ActiveLang::En => "Preferences & Windows Integration",
        }
    }

    pub fn btn_done(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Готово",
            ActiveLang::De => "Fertig",
            ActiveLang::Es => "Listo",
            ActiveLang::Fr => "Terminé",
            ActiveLang::En => "Done",
        }
    }

    pub fn btn_cancel(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Отмена",
            ActiveLang::De => "Abbrechen",
            ActiveLang::Es => "Cancelar",
            ActiveLang::Fr => "Annuler",
            ActiveLang::En => "Cancel",
        }
    }

    pub fn sec_language(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Язык интерфейса",
            ActiveLang::De => "Sprache",
            ActiveLang::Es => "Idioma",
            ActiveLang::Fr => "Langue",
            ActiveLang::En => "Language",
        }
    }

    pub fn sec_appearance(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Тема оформления",
            ActiveLang::De => "Erscheinungsbild",
            ActiveLang::Es => "Apariencia",
            ActiveLang::Fr => "Apparence",
            ActiveLang::En => "Appearance",
        }
    }

    pub fn sec_navigation(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Навигация и зум",
            ActiveLang::De => "Navigation & Zoom",
            ActiveLang::Es => "Navegación y zoom",
            ActiveLang::Fr => "Navigation et zoom",
            ActiveLang::En => "Navigation & Zoom",
        }
    }

    pub fn sec_quality(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Чёткость масштабирования",
            ActiveLang::De => "Skalierungsqualität",
            ActiveLang::Es => "Calidad de escalado",
            ActiveLang::Fr => "Qualité de mise à l'échelle",
            ActiveLang::En => "Image Scaling Quality",
        }
    }

    pub fn desc_quality(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Как сглаживаются пиксели при зуме: «Плавный» — для большинства фото, «Чёткий» — максимум деталей, «Пиксельный» — для пиксель-арта.",
            ActiveLang::De => "Steuert die Kantenglättung beim Zoomen: „Glatt“ für Fotos, „Scharf“ für feine Details, „Pixel“ für Pixel-Art.",
            ActiveLang::Es => "Controla cómo se suavizan los píxeles al hacer zoom: «Suave» para fotos, «Nítido» para detalles, «Píxel» para pixel art.",
            ActiveLang::Fr => "Contrôle le lissage des pixels lors du zoom : « Fluide » pour les photos, « Net » pour les détails, « Pixel » pour le pixel art.",
            ActiveLang::En => "Controls how pixels are smoothed when zooming: Smooth works best for most photos, Sharp adds crisp detail, Pixel preserves raw edges.",
        }
    }

    pub fn sec_windows(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Открытие файлов в Windows",
            ActiveLang::De => "Windows-Integration",
            ActiveLang::Es => "Integración con Windows",
            ActiveLang::Fr => "Intégration Windows",
            ActiveLang::En => "Windows File Associations",
        }
    }

    pub fn desc_windows_assoc(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Добавляет Image-Viewer в системное меню «Открыть с помощью» для PNG, JPG, WebP, GIF, SVG и других форматов (права администратора не нужны).",
            ActiveLang::De => "Fügt Image-Viewer zum Windows-Menü „Öffnen mit“ für PNG, JPG, WebP, GIF, SVG und mehr hinzu (keine Admin-Rechte nötig).",
            ActiveLang::Es => "Añade Image-Viewer al menú «Abrir con» de Windows para PNG, JPG, WebP, GIF, SVG y más (sin permisos de administrador).",
            ActiveLang::Fr => "Ajoute Image-Viewer au menu Windows « Ouvrir avec » pour PNG, JPG, WebP, GIF, SVG et plus (sans droits administrateur).",
            ActiveLang::En => "Adds Image-Viewer to Windows 'Open with' for PNG, JPG, WebP, GIF, SVG, and more (no administrator rights required).",
        }
    }

    pub fn sec_glass(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Стекло и производительность",
            ActiveLang::De => "Glas & Leistung",
            ActiveLang::Es => "Cristal y rendimiento",
            ActiveLang::Fr => "Verre et performances",
            ActiveLang::En => "Glass & Performance",
        }
    }

    pub fn slider_zoom_sens(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Чувствительность зума",
            ActiveLang::De => "Zoom-Empfindlichkeit",
            ActiveLang::Es => "Sensibilidad de zoom",
            ActiveLang::Fr => "Sensibilité du zoom",
            ActiveLang::En => "Zoom Sensitivity",
        }
    }

    pub fn slider_zoom_value(self, pct: i32) -> String {
        match self.lang {
            ActiveLang::Ru => format!("~{pct}% / шаг"),
            ActiveLang::De => format!("~{pct}% / Schritt"),
            ActiveLang::Es => format!("~{pct}% / paso"),
            ActiveLang::Fr => format!("~{pct}% / cran"),
            ActiveLang::En => format!("~{pct}% / step"),
        }
    }

    pub fn slider_autohide_value(self, secs: f32) -> String {
        if secs <= 0.05 {
            match self.lang {
                ActiveLang::Ru => "Выкл".to_owned(),
                ActiveLang::De => "Aus".to_owned(),
                ActiveLang::Es => "Siempre visible".to_owned(),
                ActiveLang::Fr => "Désactivé".to_owned(),
                ActiveLang::En => "Off".to_owned(),
            }
        } else {
            match self.lang {
                ActiveLang::Ru => format!("{secs:.1} с"),
                _ => format!("{secs:.1} s"),
            }
        }
    }

    pub fn slider_glass_opacity(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Плотность стекла",
            ActiveLang::De => "Glas-Deckkraft",
            ActiveLang::Es => "Opacidad del cristal",
            ActiveLang::Fr => "Opacité du verre",
            ActiveLang::En => "Glass Opacity",
        }
    }

    pub fn slider_ambient(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Фоновое свечение",
            ActiveLang::De => "Umgebungslicht",
            ActiveLang::Es => "Brillo ambiental",
            ActiveLang::Fr => "Lueur ambiante",
            ActiveLang::En => "Ambient Glow",
        }
    }

    pub fn slider_grain(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Микрозерно",
            ActiveLang::De => "Mikrokorn",
            ActiveLang::Es => "Grano fino",
            ActiveLang::Fr => "Grain fin",
            ActiveLang::En => "Anti-Banding Grain",
        }
    }

    pub fn slider_autohide(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Автоскрытие панели",
            ActiveLang::De => "HUD automatisch ausblenden",
            ActiveLang::Es => "Ocultar barra automáticamente",
            ActiveLang::Fr => "Masquage auto de la barre",
            ActiveLang::En => "Auto-Hide Controls",
        }
    }

    pub fn slider_ram(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Лимит кэша в памяти",
            ActiveLang::De => "RAM-Cache-Limit",
            ActiveLang::Es => "Límite de caché RAM",
            ActiveLang::Fr => "Limite du cache RAM",
            ActiveLang::En => "RAM Cache Limit",
        }
    }

    pub fn chk_backdrop(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Системный фон Windows Acrylic / Mica",
            ActiveLang::De => "Windows Acrylic / Mica Effekt",
            ActiveLang::Es => "Fondo Windows Acrylic / Mica",
            ActiveLang::Fr => "Effet Windows Acrylic / Mica",
            ActiveLang::En => "Windows DWM Acrylic / Mica backdrop",
        }
    }

    pub fn btn_register_assoc(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Добавить в «Открыть с помощью»",
            ActiveLang::De => "Zu „Öffnen mit“ hinzufügen",
            ActiveLang::Es => "Añadir a «Abrir con»",
            ActiveLang::Fr => "Ajouter à « Ouvrir avec »",
            ActiveLang::En => "Add to Windows 'Open with'",
        }
    }

    pub fn theme_label(self, theme: ThemeMode) -> &'static str {
        match (self.lang, theme) {
            (ActiveLang::Ru, ThemeMode::NeoDarkGlass) => "Тёмное стекло",
            (ActiveLang::Ru, ThemeMode::NeoLightFrosted) => "Светлый мат",
            (ActiveLang::Ru, ThemeMode::Auto) => "Авто (Windows)",
            (ActiveLang::De, ThemeMode::NeoDarkGlass) => "Dunkles Glas",
            (ActiveLang::De, ThemeMode::NeoLightFrosted) => "Helles Glas",
            (ActiveLang::De, ThemeMode::Auto) => "Auto (Windows)",
            (ActiveLang::Es, ThemeMode::NeoDarkGlass) => "Cristal oscuro",
            (ActiveLang::Es, ThemeMode::NeoLightFrosted) => "Cristal claro",
            (ActiveLang::Es, ThemeMode::Auto) => "Auto (Windows)",
            (ActiveLang::Fr, ThemeMode::NeoDarkGlass) => "Verre sombre",
            (ActiveLang::Fr, ThemeMode::NeoLightFrosted) => "Verre clair",
            (ActiveLang::Fr, ThemeMode::Auto) => "Auto (Windows)",
            (ActiveLang::En, other) => other.label(),
        }
    }

    pub fn wheel_label(self, wb: WheelBehavior) -> &'static str {
        match (self.lang, wb) {
            (ActiveLang::Ru, WheelBehavior::Zoom) => "Зум к курсору",
            (ActiveLang::Ru, WheelBehavior::Navigate) => "Листать фото",
            (ActiveLang::De, WheelBehavior::Zoom) => "Zum Cursor zoomen",
            (ActiveLang::De, WheelBehavior::Navigate) => "Bilder wechseln",
            (ActiveLang::Es, WheelBehavior::Zoom) => "Zoom al cursor",
            (ActiveLang::Es, WheelBehavior::Navigate) => "Cambiar imagen",
            (ActiveLang::Fr, WheelBehavior::Zoom) => "Zoom au curseur",
            (ActiveLang::Fr, WheelBehavior::Navigate) => "Changer d'image",
            (ActiveLang::En, other) => other.label(),
        }
    }

    pub fn filter_label(self, f: SamplingFilter) -> &'static str {
        match (self.lang, f) {
            (ActiveLang::Ru, SamplingFilter::Nearest) => "Пиксельный",
            (ActiveLang::Ru, SamplingFilter::Bilinear) => "Быстрый",
            (ActiveLang::Ru, SamplingFilter::Bicubic) => "Плавный",
            (ActiveLang::Ru, SamplingFilter::Lanczos3) => "Чёткий",
            (ActiveLang::De, SamplingFilter::Nearest) => "Pixel",
            (ActiveLang::De, SamplingFilter::Bilinear) => "Schnell",
            (ActiveLang::De, SamplingFilter::Bicubic) => "Glatt",
            (ActiveLang::De, SamplingFilter::Lanczos3) => "Scharf",
            (ActiveLang::Es, SamplingFilter::Nearest) => "Píxel",
            (ActiveLang::Es, SamplingFilter::Bilinear) => "Rápido",
            (ActiveLang::Es, SamplingFilter::Bicubic) => "Suave",
            (ActiveLang::Es, SamplingFilter::Lanczos3) => "Nítido",
            (ActiveLang::Fr, SamplingFilter::Nearest) => "Pixel",
            (ActiveLang::Fr, SamplingFilter::Bilinear) => "Rapide",
            (ActiveLang::Fr, SamplingFilter::Bicubic) => "Fluide",
            (ActiveLang::Fr, SamplingFilter::Lanczos3) => "Net",
            (ActiveLang::En, SamplingFilter::Nearest) => "Pixel",
            (ActiveLang::En, SamplingFilter::Bilinear) => "Fast",
            (ActiveLang::En, SamplingFilter::Bicubic) => "Smooth",
            (ActiveLang::En, SamplingFilter::Lanczos3) => "Sharp",
        }
    }

    pub fn drop_title(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Перетащите изображение или папку",
            ActiveLang::De => "Bild oder Ordner ablegen",
            ActiveLang::Es => "Suelta una imagen o carpeta",
            ActiveLang::Fr => "Déposez une image ou un dossier",
            ActiveLang::En => "Drop image or folder",
        }
    }

    pub fn rename_title(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Переименовать файл",
            ActiveLang::De => "Datei umbenennen",
            ActiveLang::Es => "Renombrar archivo",
            ActiveLang::Fr => "Renommer le fichier",
            ActiveLang::En => "Rename Image",
        }
    }

    pub fn loading(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Загрузка…",
            ActiveLang::De => "Wird geladen…",
            ActiveLang::Es => "Cargando…",
            ActiveLang::Fr => "Chargement…",
            ActiveLang::En => "Loading…",
        }
    }

    // --- Welcome Home Screen ---
    pub fn home_subtitle(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Откройте изображение или перетащите файл в это окно",
            ActiveLang::De => "Bild öffnen oder eine Datei hierher ziehen",
            ActiveLang::Es => "Abre una imagen o arrastra un archivo aquí",
            ActiveLang::Fr => "Ouvrez une image ou déposez un fichier ici",
            ActiveLang::En => "Open an image or drop any file anywhere here",
        }
    }

    pub fn btn_open_image(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Открыть изображение",
            ActiveLang::De => "Bild öffnen",
            ActiveLang::Es => "Abrir imagen",
            ActiveLang::Fr => "Ouvrir une image",
            ActiveLang::En => "Open Image",
        }
    }

    pub fn btn_open_folder(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Открыть папку",
            ActiveLang::De => "Ordner öffnen",
            ActiveLang::Es => "Abrir carpeta",
            ActiveLang::Fr => "Ouvrir un dossier",
            ActiveLang::En => "Open Folder",
        }
    }

    pub fn menu_open_folder(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Открыть папку…",
            ActiveLang::De => "Ordner öffnen…",
            ActiveLang::Es => "Abrir carpeta…",
            ActiveLang::Fr => "Ouvrir un dossier…",
            ActiveLang::En => "Open Folder…",
        }
    }

    // --- Interactive On-Canvas Crop Tool ---
    pub fn crop_hint(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Тяните углы рамки или выделите новую область мышкой",
            ActiveLang::De => "Ecken ziehen oder neuen Bereich mit der Maus aufziehen",
            ActiveLang::Es => "Arrastra las esquinas o dibuja una nueva área",
            ActiveLang::Fr => "Tirez les coins ou tracez une nouvelle zone",
            ActiveLang::En => "Drag handles to adjust or draw a new region with your mouse",
        }
    }

    pub fn crop_free(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Свободно",
            ActiveLang::De => "Frei",
            ActiveLang::Es => "Libre",
            ActiveLang::Fr => "Libre",
            ActiveLang::En => "Free",
        }
    }

    pub fn crop_reset(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сбросить",
            ActiveLang::De => "Zurücksetzen",
            ActiveLang::Es => "Restablecer",
            ActiveLang::Fr => "Réinitialiser",
            ActiveLang::En => "Reset",
        }
    }

    pub fn crop_copy(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Копировать",
            ActiveLang::De => "Kopieren",
            ActiveLang::Es => "Copiar",
            ActiveLang::Fr => "Copier",
            ActiveLang::En => "Copy",
        }
    }

    pub fn crop_save_as(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сохранить как…",
            ActiveLang::De => "Speichern unter…",
            ActiveLang::Es => "Guardar como…",
            ActiveLang::Fr => "Enregistrer sous…",
            ActiveLang::En => "Save As…",
        }
    }

    pub fn toast_cropped_copied(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Выделенная область скопирована в буфер обмена",
            ActiveLang::De => "Ausschnitt in die Zwischenablage kopiert",
            ActiveLang::Es => "Recorte copiado al portapapeles",
            ActiveLang::Fr => "Sélection copiée dans le presse-papiers",
            ActiveLang::En => "Cropped region copied to clipboard",
        }
    }

    pub fn toast_saved_copy(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Обрезанная копия сохранена",
            ActiveLang::De => "Zugeschnittene Kopie gespeichert",
            ActiveLang::Es => "Copia recortada guardada",
            ActiveLang::Fr => "Copie rognée enregistrée",
            ActiveLang::En => "Cropped copy saved",
        }
    }

    // --- Transparency Backdrop Tools & Settings (PNG / SVG / WebP) ---
    pub fn sec_transparency(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Прозрачный фон (PNG / SVG)",
            ActiveLang::De => "Transparenter Hintergrund (PNG / SVG)",
            ActiveLang::Es => "Fondo transparente (PNG / SVG)",
            ActiveLang::Fr => "Fond transparent (PNG / SVG)",
            ActiveLang::En => "Transparent Images (PNG / SVG)",
        }
    }

    pub fn desc_transparency(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => {
                "Фон под картинками без фона: «Без фона» — чистый холст без клетки; «Светлый» и «Тёмный» удобны для проверки логотипов и иконок."
            }
            ActiveLang::De => {
                "Hintergrund für Bilder ohne Hintergrund: „Ohne“ zeigt eine ruhige Fläche; „Hell“ und „Dunkel“ helfen beim Prüfen von Logos und Icons."
            }
            ActiveLang::Es => {
                "Fondo para imágenes sin fondo: «Sin fondo» mantiene un lienzo limpio; «Claro» y «Oscuro» ayudan a revisar logos e iconos."
            }
            ActiveLang::Fr => {
                "Arrière-plan des images sans fond : « Aucun » garde un canevas pur ; « Clair » et « Sombre » facilitent le contrôle des logos et icônes."
            }
            ActiveLang::En => {
                "Backdrop behind images with transparency: 'Clean' floats seamlessly without a grid; 'Light' and 'Dark' help inspect logos and icons."
            }
        }
    }

    pub fn transparency_label(self, mode: TransparencyBackdrop) -> &'static str {
        match (self.lang, mode) {
            (ActiveLang::Ru, TransparencyBackdrop::None) => "Без фона",
            (ActiveLang::Ru, TransparencyBackdrop::SubtleChecker) => "Сетка",
            (ActiveLang::Ru, TransparencyBackdrop::Light) => "Светлый",
            (ActiveLang::Ru, TransparencyBackdrop::Dark) => "Тёмный",
            (ActiveLang::Ru, TransparencyBackdrop::NeutralGray) => "Серый",
            (ActiveLang::De, TransparencyBackdrop::None) => "Ohne",
            (ActiveLang::De, TransparencyBackdrop::SubtleChecker) => "Raster",
            (ActiveLang::De, TransparencyBackdrop::Light) => "Hell",
            (ActiveLang::De, TransparencyBackdrop::Dark) => "Dunkel",
            (ActiveLang::De, TransparencyBackdrop::NeutralGray) => "Grau",
            (ActiveLang::Es, TransparencyBackdrop::None) => "Sin fondo",
            (ActiveLang::Es, TransparencyBackdrop::SubtleChecker) => "Cuadrícula",
            (ActiveLang::Es, TransparencyBackdrop::Light) => "Claro",
            (ActiveLang::Es, TransparencyBackdrop::Dark) => "Oscuro",
            (ActiveLang::Es, TransparencyBackdrop::NeutralGray) => "Gris",
            (ActiveLang::Fr, TransparencyBackdrop::None) => "Aucun",
            (ActiveLang::Fr, TransparencyBackdrop::SubtleChecker) => "Grille",
            (ActiveLang::Fr, TransparencyBackdrop::Light) => "Clair",
            (ActiveLang::Fr, TransparencyBackdrop::Dark) => "Sombre",
            (ActiveLang::Fr, TransparencyBackdrop::NeutralGray) => "Gris",
            (ActiveLang::En, TransparencyBackdrop::None) => "Clean",
            (ActiveLang::En, TransparencyBackdrop::SubtleChecker) => "Grid",
            (ActiveLang::En, TransparencyBackdrop::Light) => "Light",
            (ActiveLang::En, TransparencyBackdrop::Dark) => "Dark",
            (ActiveLang::En, TransparencyBackdrop::NeutralGray) => "Gray",
        }
    }

    pub fn slider_checker_size(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Размер клетки сетки",
            ActiveLang::De => "Rastergröße",
            ActiveLang::Es => "Tamaño de cuadrícula",
            ActiveLang::Fr => "Taille de la grille",
            ActiveLang::En => "Grid Cell Size",
        }
    }

    pub fn chk_transparent_bounds(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Показывать тонкую рамку границ PNG",
            ActiveLang::De => "Feinen Rahmen um transparente Bilder anzeigen",
            ActiveLang::Es => "Mostrar borde sutil en imágenes PNG",
            ActiveLang::Fr => "Afficher un fin cadre autour des PNG",
            ActiveLang::En => "Show subtle canvas outline on transparent images",
        }
    }

    pub fn tip_transparent_bounds(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Показать / скрыть контур границ PNG",
            ActiveLang::De => "Bildgrenzen ein-/ausblenden",
            ActiveLang::Es => "Mostrar / ocultar bordes del lienzo PNG",
            ActiveLang::Fr => "Afficher / masquer les bords du PNG",
            ActiveLang::En => "Toggle subtle PNG canvas outline",
        }
    }

    pub fn menu_cycle_backdrop(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сменить фон прозрачности",
            ActiveLang::De => "Transparenz-Hintergrund wechseln",
            ActiveLang::Es => "Cambiar fondo de transparencia",
            ActiveLang::Fr => "Changer le fond transparent",
            ActiveLang::En => "Cycle PNG Backdrop",
        }
    }

    pub fn toast_backdrop_changed(self, mode: TransparencyBackdrop) -> String {
        let lbl = self.transparency_label(mode);
        match self.lang {
            ActiveLang::Ru => format!("Фон прозрачности: {lbl}"),
            ActiveLang::De => format!("Hintergrund: {lbl}"),
            ActiveLang::Es => format!("Fondo: {lbl}"),
            ActiveLang::Fr => format!("Arrière-plan : {lbl}"),
            ActiveLang::En => format!("PNG Backdrop: {lbl}"),
        }
    }

    pub fn hotkey_category(self, cat: &'static str) -> &'static str {
        if self.lang != ActiveLang::Ru {
            return cat;
        }
        match cat {
            "Navigation" => "Навигация",
            "View & Zoom" => "Масштаб и вид",
            "Transform" => "Преобразование",
            "Actions" => "Действия",
            "Interface" => "Интерфейс",
            other => other,
        }
    }

    pub fn hotkey_desc(self, desc: &'static str) -> &'static str {
        if self.lang != ActiveLang::Ru {
            return desc;
        }
        match desc {
            "Previous / Next image in folder" => "Предыдущее / следующее изображение",
            "Jump to first / last image" => "Первое / последнее изображение",
            "Jump to random image" => "Случайное изображение",
            "Open image file" => "Открыть файл",
            "Zoom smoothly toward cursor" => "Плавный зум к курсору",
            "Fit image to window" => "Вписать изображение в окно",
            "Actual pixels (1:1 zoom)" => "Оригинальный размер (1:1)",
            "Fill window viewport" => "Заполнить окно",
            "Rotate 90° CCW / CW (non-destructive)" => "Повернуть на 90° влево / вправо",
            "Flip horizontal / vertical" => "Отразить по горизонтали / вертикали",
            "Quick crop & rotate export copy" => "Быстрая обрезка и экспорт копии",
            "Copy image / copy full file path" => "Копировать изображение / путь",
            "Rename current file" => "Переименовать текущий файл",
            "Move file safely to Recycle Bin" => "Переместить файл в Корзину",
            "Reveal file in Windows Explorer" => "Показать файл в Проводнике",
            "Toggle Inspector & Histogram drawer" => "Показать / скрыть инспектор",
            "Toggle bottom filmstrip" => "Показать / скрыть ленту миниатюр",
            "Cycle transparent PNG backdrop" => "Сменить фон для прозрачных PNG",
            "Open Settings panel" => "Открыть настройки",
            "Toggle Fullscreen mode" => "Полноэкранный режим",
            "Toggle this Hotkeys overlay" => "Показать горячие клавиши",
            "Pause / resume GIF or WebP animation" => "Пауза / продолжить GIF или WebP",
            "Close modal / exit fullscreen" => "Закрыть окно / выйти из полноэкранного",
            other => other,
        }
    }
}
