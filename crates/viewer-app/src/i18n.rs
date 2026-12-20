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

    pub fn menu_check_updates(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Проверить обновления",
            ActiveLang::De => "Nach Updates suchen",
            ActiveLang::Es => "Buscar actualizaciones",
            ActiveLang::Fr => "Vérifier les mises à jour",
            ActiveLang::En => "Check for Updates",
        }
    }

    pub fn sec_updates(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Обновления приложения",
            ActiveLang::De => "App-Updates",
            ActiveLang::Es => "Actualizaciones",
            ActiveLang::Fr => "Mises à jour",
            ActiveLang::En => "Application Updates",
        }
    }

    pub fn desc_updates(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => {
                "Проверяет новые релизы на GitHub, проверяет контрольную сумму SHA-256 и обновляет приложение на месте без переустановки."
            }
            ActiveLang::De => {
                "Prüft GitHub Releases, verifiziert die SHA-256-Prüfsumme und aktualisiert die App direkt ohne Neuinstallation."
            }
            ActiveLang::Es => {
                "Comprueba GitHub Releases, verifica la suma SHA-256 y actualiza la aplicación sin reinstalar."
            }
            ActiveLang::Fr => {
                "Vérifie GitHub Releases, contrôle la somme SHA-256 et met à jour l'application sans réinstaller."
            }
            ActiveLang::En => {
                "Checks GitHub Releases, verifies SHA-256 checksums, and updates the app in-place without reinstalling."
            }
        }
    }

    pub fn chk_auto_updates(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Автоматически проверять обновления при запуске",
            ActiveLang::De => "Beim Start automatisch nach Updates suchen",
            ActiveLang::Es => "Buscar actualizaciones automáticamente al iniciar",
            ActiveLang::Fr => "Vérifier automatiquement au démarrage",
            ActiveLang::En => "Automatically check for updates on startup",
        }
    }

    pub fn btn_check_updates(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Проверить сейчас",
            ActiveLang::De => "Jetzt prüfen",
            ActiveLang::Es => "Comprobar ahora",
            ActiveLang::Fr => "Vérifier maintenant",
            ActiveLang::En => "Check Now",
        }
    }

    pub fn btn_update_now(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Обновить",
            ActiveLang::De => "Aktualisieren",
            ActiveLang::Es => "Actualizar",
            ActiveLang::Fr => "Mettre à jour",
            ActiveLang::En => "Update",
        }
    }

    pub fn btn_update_restart(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Обновить и перезапустить",
            ActiveLang::De => "Aktualisieren & neu starten",
            ActiveLang::Es => "Actualizar y reiniciar",
            ActiveLang::Fr => "Mettre à jour et relancer",
            ActiveLang::En => "Update & Restart",
        }
    }

    pub fn update_current_ver(self, ver: &str) -> String {
        match self.lang {
            ActiveLang::Ru => format!("Установлена версия v{ver}"),
            ActiveLang::De => format!("Installierte Version: v{ver}"),
            ActiveLang::Es => format!("Versión instalada: v{ver}"),
            ActiveLang::Fr => format!("Version installée : v{ver}"),
            ActiveLang::En => format!("Installed version: v{ver}"),
        }
    }

    pub fn update_checking(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Проверка обновлений…",
            ActiveLang::De => "Suche nach Updates…",
            ActiveLang::Es => "Buscando actualizaciones…",
            ActiveLang::Fr => "Recherche de mises à jour…",
            ActiveLang::En => "Checking for updates…",
        }
    }

    pub fn update_up_to_date(self, ver: &str) -> String {
        match self.lang {
            ActiveLang::Ru => format!("Установлена последняя версия ({ver})"),
            ActiveLang::De => format!("Aktuellste Version installiert ({ver})"),
            ActiveLang::Es => format!("Tienes la última versión ({ver})"),
            ActiveLang::Fr => format!("Vous avez la dernière version ({ver})"),
            ActiveLang::En => format!("You're up to date ({ver})"),
        }
    }

    pub fn update_available_short(self, tag: &str) -> String {
        match self.lang {
            ActiveLang::Ru => format!("Доступна версия {tag}"),
            ActiveLang::De => format!("Update {tag} verfügbar"),
            ActiveLang::Es => format!("Disponible {tag}"),
            ActiveLang::Fr => format!("Version {tag} disponible"),
            ActiveLang::En => format!("Update {tag} available"),
        }
    }

    pub fn update_downloading(self, pct: u32) -> String {
        match self.lang {
            ActiveLang::Ru => format!("Загрузка обновления… {pct}%"),
            ActiveLang::De => format!("Update wird geladen… {pct}%"),
            ActiveLang::Es => format!("Descargando actualización… {pct}%"),
            ActiveLang::Fr => format!("Téléchargement… {pct}%"),
            ActiveLang::En => format!("Downloading update… {pct}%"),
        }
    }

    pub fn update_installing(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Проверка SHA-256 и установка…",
            ActiveLang::De => "SHA-256 wird geprüft & installiert…",
            ActiveLang::Es => "Verificando SHA-256 e instalando…",
            ActiveLang::Fr => "Vérification SHA-256 et installation…",
            ActiveLang::En => "Verifying SHA-256 & installing…",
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

    pub fn btn_copy_palette(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Палитра",
            ActiveLang::De => "Palette",
            ActiveLang::Es => "Paleta",
            ActiveLang::Fr => "Palette",
            ActiveLang::En => "Palette",
        }
    }

    pub fn btn_copy_all_info(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Все сведения",
            ActiveLang::De => "Alle Infos",
            ActiveLang::Es => "Copiar todo",
            ActiveLang::Fr => "Tout copier",
            ActiveLang::En => "Copy All",
        }
    }

    pub fn tip_inspector_customize(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Настроить панель сведений",
            ActiveLang::De => "Detailbereich anpassen",
            ActiveLang::Es => "Personalizar panel de detalles",
            ActiveLang::Fr => "Personnaliser les détails",
            ActiveLang::En => "Customize Details panel",
        }
    }

    pub fn tip_inspector_hide(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Скрыть панель сведений (I)",
            ActiveLang::De => "Details ausblenden (I)",
            ActiveLang::Es => "Ocultar detalles (I)",
            ActiveLang::Fr => "Masquer les détails (I)",
            ActiveLang::En => "Hide Details panel (I)",
        }
    }

    pub fn tip_inspector_show(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Показать сведения (I)",
            ActiveLang::De => "Details einblenden (I)",
            ActiveLang::Es => "Mostrar detalles (I)",
            ActiveLang::Fr => "Afficher les détails (I)",
            ActiveLang::En => "Show Details panel (I)",
        }
    }

    pub fn tip_inspector_resize(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Потяните край, чтобы изменить ширину (двойной клик — сброс)",
            ActiveLang::De => "Ziehen zum Ändern der Breite (Doppelklick zum Zurücksetzen)",
            ActiveLang::Es => "Arrastra para cambiar el ancho (doble clic para restablecer)",
            ActiveLang::Fr => "Glisser pour redimensionner (double-clic pour réinitialiser)",
            ActiveLang::En => "Drag edge to resize width (double-click to reset)",
        }
    }

    pub fn insp_customize_title(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Настройка панели",
            ActiveLang::De => "Panel anpassen",
            ActiveLang::Es => "Personalizar panel",
            ActiveLang::Fr => "Personnaliser",
            ActiveLang::En => "Customize Panel",
        }
    }

    pub fn insp_width_label(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Ширина",
            ActiveLang::De => "Breite",
            ActiveLang::Es => "Ancho",
            ActiveLang::Fr => "Largeur",
            ActiveLang::En => "Width",
        }
    }

    pub fn insp_width_narrow(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Узкая",
            ActiveLang::De => "Schmal",
            ActiveLang::Es => "Estrecho",
            ActiveLang::Fr => "Étroit",
            ActiveLang::En => "Narrow",
        }
    }

    pub fn insp_width_normal(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Обычная",
            ActiveLang::De => "Normal",
            ActiveLang::Es => "Normal",
            ActiveLang::Fr => "Normal",
            ActiveLang::En => "Normal",
        }
    }

    pub fn insp_width_wide(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Широкая",
            ActiveLang::De => "Breit",
            ActiveLang::Es => "Ancho",
            ActiveLang::Fr => "Large",
            ActiveLang::En => "Wide",
        }
    }

    pub fn insp_compact_mode(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Компактные строки",
            ActiveLang::De => "Kompakte Ansicht",
            ActiveLang::Es => "Vista compacta",
            ActiveLang::Fr => "Mode compact",
            ActiveLang::En => "Compact rows",
        }
    }

    pub fn insp_sections_label(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Видимые разделы",
            ActiveLang::De => "Sichtbare Bereiche",
            ActiveLang::Es => "Secciones visibles",
            ActiveLang::Fr => "Sections visibles",
            ActiveLang::En => "Visible sections",
        }
    }

    pub fn insp_reset(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сбросить",
            ActiveLang::De => "Zurücksetzen",
            ActiveLang::Es => "Restablecer",
            ActiveLang::Fr => "Réinitialiser",
            ActiveLang::En => "Reset",
        }
    }

    pub fn sec_pixel_loupe(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Пипетка (пиксель)",
            ActiveLang::De => "Pipette (Pixel)",
            ActiveLang::Es => "Cuentagotas",
            ActiveLang::Fr => "Pipette (pixel)",
            ActiveLang::En => "Pixel Loupe",
        }
    }

    pub fn sec_analysis(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Анализ и печать",
            ActiveLang::De => "Analyse & Druck",
            ActiveLang::Es => "Análisis e impresión",
            ActiveLang::Fr => "Analyse & impression",
            ActiveLang::En => "Analysis & Print",
        }
    }

    pub fn sec_actions(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Действия",
            ActiveLang::De => "Aktionen",
            ActiveLang::Es => "Acciones",
            ActiveLang::Fr => "Actions",
            ActiveLang::En => "Actions",
        }
    }

    pub fn loupe_hint(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Наведите курсор на изображение",
            ActiveLang::De => "Maus über das Bild bewegen",
            ActiveLang::Es => "Pasa el cursor sobre la imagen",
            ActiveLang::Fr => "Survolez l'image pour lire un pixel",
            ActiveLang::En => "Hover over the image to inspect",
        }
    }

    pub fn tone_shadows(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Тени",
            ActiveLang::De => "Tiefen",
            ActiveLang::Es => "Sombras",
            ActiveLang::Fr => "Ombres",
            ActiveLang::En => "Shadows",
        }
    }

    pub fn tone_midtones(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сред.",
            ActiveLang::De => "Mitten",
            ActiveLang::Es => "Medios",
            ActiveLang::Fr => "Moyens",
            ActiveLang::En => "Mid",
        }
    }

    pub fn tone_highlights(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Света",
            ActiveLang::De => "Lichter",
            ActiveLang::Es => "Luces",
            ActiveLang::Fr => "Hautes",
            ActiveLang::En => "Lights",
        }
    }

    pub fn row_contrast(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Контраст (RMS)",
            ActiveLang::De => "Kontrast (RMS)",
            ActiveLang::Es => "Contraste (RMS)",
            ActiveLang::Fr => "Contraste (RMS)",
            ActiveLang::En => "Contrast (RMS)",
        }
    }

    pub fn row_saturation(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Насыщенность",
            ActiveLang::De => "Sättigung",
            ActiveLang::Es => "Saturación",
            ActiveLang::Fr => "Saturation",
            ActiveLang::En => "Saturation",
        }
    }

    pub fn row_clipping(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Отсечка (чёрн/бел)",
            ActiveLang::De => "Clipping (S/W)",
            ActiveLang::Es => "Recorte (N/B)",
            ActiveLang::Fr => "Écrêtage (N/B)",
            ActiveLang::En => "Clipping (B/W)",
        }
    }

    pub fn row_alpha_pct(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Прозрачных пикс.",
            ActiveLang::De => "Transparente Px",
            ActiveLang::Es => "Píxeles transp.",
            ActiveLang::Fr => "Pixels transp.",
            ActiveLang::En => "Transparent px",
        }
    }

    pub fn row_raw_memory(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "В памяти (RGBA)",
            ActiveLang::De => "Unkomprimiert",
            ActiveLang::Es => "Sin comprimir",
            ActiveLang::Fr => "Non compressé",
            ActiveLang::En => "Uncompressed",
        }
    }

    pub fn row_compression(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сжатие / BPP",
            ActiveLang::De => "Kompression / BPP",
            ActiveLang::Es => "Compresión / BPP",
            ActiveLang::Fr => "Compression / BPP",
            ActiveLang::En => "Compression / BPP",
        }
    }

    pub fn row_print_300dpi(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Печать (300 DPI)",
            ActiveLang::De => "Druck (300 DPI)",
            ActiveLang::Es => "Impresión (300 DPI)",
            ActiveLang::Fr => "Impression (300 DPI)",
            ActiveLang::En => "Print (300 DPI)",
        }
    }

    pub fn layout_landscape(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Альбомный",
            ActiveLang::De => "Querformat",
            ActiveLang::Es => "Horizontal",
            ActiveLang::Fr => "Paysage",
            ActiveLang::En => "Landscape",
        }
    }

    pub fn layout_portrait(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Портретный",
            ActiveLang::De => "Hochformat",
            ActiveLang::Es => "Vertical",
            ActiveLang::Fr => "Portrait",
            ActiveLang::En => "Portrait",
        }
    }

    pub fn layout_square(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Квадратный",
            ActiveLang::De => "Quadratisch",
            ActiveLang::Es => "Cuadrado",
            ActiveLang::Fr => "Carré",
            ActiveLang::En => "Square",
        }
    }

    pub fn row_created(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Создан",
            ActiveLang::De => "Erstellt",
            ActiveLang::Es => "Creado",
            ActiveLang::Fr => "Créé",
            ActiveLang::En => "Created",
        }
    }

    pub fn row_focal_35mm(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Экв. 35 мм",
            ActiveLang::De => "35mm-Äquiv.",
            ActiveLang::Es => "Equiv. 35 mm",
            ActiveLang::Fr => "Équiv. 35 mm",
            ActiveLang::En => "35mm Equiv.",
        }
    }

    pub fn row_exp_bias(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Экспокоррекция",
            ActiveLang::De => "Belichtungskorr.",
            ActiveLang::Es => "Compensación EV",
            ActiveLang::Fr => "Correction EV",
            ActiveLang::En => "Exposure Bias",
        }
    }

    pub fn row_metering(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Замер",
            ActiveLang::De => "Messmethode",
            ActiveLang::Es => "Medición",
            ActiveLang::Fr => "Mesure",
            ActiveLang::En => "Metering",
        }
    }

    pub fn row_flash(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Вспышка",
            ActiveLang::De => "Blitz",
            ActiveLang::Es => "Flash",
            ActiveLang::Fr => "Flash",
            ActiveLang::En => "Flash",
        }
    }

    pub fn row_white_balance(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Баланс белого",
            ActiveLang::De => "Weißabgleich",
            ActiveLang::Es => "Balance blancos",
            ActiveLang::Fr => "Balance blancs",
            ActiveLang::En => "White Balance",
        }
    }

    pub fn row_artist(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Автор",
            ActiveLang::De => "Autor",
            ActiveLang::Es => "Autor",
            ActiveLang::Fr => "Auteur",
            ActiveLang::En => "Artist",
        }
    }

    pub fn row_copyright(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Права",
            ActiveLang::De => "Urheberrecht",
            ActiveLang::Es => "Derechos",
            ActiveLang::Fr => "Droits",
            ActiveLang::En => "Copyright",
        }
    }

    pub fn row_gps(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "GPS",
            ActiveLang::De => "GPS",
            ActiveLang::Es => "GPS",
            ActiveLang::Fr => "GPS",
            ActiveLang::En => "GPS",
        }
    }

    pub fn toast_palette_copied(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Палитра цветов скопирована",
            ActiveLang::De => "Farbpalette kopiert",
            ActiveLang::Es => "Paleta de colores copiada",
            ActiveLang::Fr => "Palette de couleurs copiée",
            ActiveLang::En => "Color palette copied",
        }
    }

    pub fn toast_info_copied(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Все сведения скопированы",
            ActiveLang::De => "Alle Bilddetails kopiert",
            ActiveLang::Es => "Todos los detalles copiados",
            ActiveLang::Fr => "Tous les détails copiés",
            ActiveLang::En => "All image details copied",
        }
    }

    pub fn toast_sha256_copied(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Хэш SHA-256 скопирован",
            ActiveLang::De => "SHA-256-Prüfsumme kopiert",
            ActiveLang::Es => "Hash SHA-256 copiado",
            ActiveLang::Fr => "Empreinte SHA-256 copiée",
            ActiveLang::En => "SHA-256 checksum copied",
        }
    }

    pub fn toast_gps_copied(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Координаты GPS скопированы",
            ActiveLang::De => "GPS-Koordinaten kopiert",
            ActiveLang::Es => "Coordenadas GPS copiadas",
            ActiveLang::Fr => "Coordonnées GPS copiées",
            ActiveLang::En => "GPS coordinates copied",
        }
    }

    pub fn tip_click_copy(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Нажмите, чтобы скопировать",
            ActiveLang::De => "Klicken zum Kopieren",
            ActiveLang::Es => "Haz clic para copiar",
            ActiveLang::Fr => "Cliquer pour copier",
            ActiveLang::En => "Click to copy",
        }
    }

    // --- Upgraded Eyedropper ("Пипетка") & Interactive Histogram ---
    pub fn btn_eyedropper_pick(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Выбрать (K)",
            ActiveLang::De => "Wählen (K)",
            ActiveLang::Es => "Elegir (K)",
            ActiveLang::Fr => "Choisir (K)",
            ActiveLang::En => "Pick (K)",
        }
    }

    pub fn btn_eyedropper_active(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Выбор активен",
            ActiveLang::De => "Aktiv…",
            ActiveLang::Es => "Activo…",
            ActiveLang::Fr => "Actif…",
            ActiveLang::En => "Picking…",
        }
    }

    pub fn tip_eyedropper_mode(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Включить пипетку с лупой: клик по картинке закрепляет цвет (K, Esc — выход)",
            ActiveLang::De => "Pipette mit Lupe aktivieren: Klick fixiert die Farbe (K, Esc zum Beenden)",
            ActiveLang::Es => "Activar cuentagotas con lupa: haz clic para fijar el color (K, Esc para salir)",
            ActiveLang::Fr => "Activer la pipette avec loupe : cliquer pour verrouiller (K, Échap pour quitter)",
            ActiveLang::En => "Activate Eyedropper loupe: click image to pin color (K, Esc to exit)",
        }
    }

    pub fn eyedropper_pinned_badge(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Закреплён",
            ActiveLang::De => "Fixiert",
            ActiveLang::Es => "Fijado",
            ActiveLang::Fr => "Verrouillé",
            ActiveLang::En => "Pinned",
        }
    }

    pub fn eyedropper_live_badge(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Курсор",
            ActiveLang::De => "Live",
            ActiveLang::Es => "Cursor",
            ActiveLang::Fr => "Direct",
            ActiveLang::En => "Live",
        }
    }

    pub fn btn_unpin(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Открепить",
            ActiveLang::De => "Lösen",
            ActiveLang::Es => "Soltar",
            ActiveLang::Fr => "Déverrouiller",
            ActiveLang::En => "Unpin",
        }
    }

    pub fn btn_pin_current(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Закрепить",
            ActiveLang::De => "Fixieren",
            ActiveLang::Es => "Fijar",
            ActiveLang::Fr => "Épingler",
            ActiveLang::En => "Pin",
        }
    }

    pub fn eyedropper_history_label(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "История проб",
            ActiveLang::De => "Verlauf",
            ActiveLang::Es => "Historial",
            ActiveLang::Fr => "Historique",
            ActiveLang::En => "Picked history",
        }
    }

    pub fn btn_clear_short(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Очистить",
            ActiveLang::De => "Leeren",
            ActiveLang::Es => "Limpiar",
            ActiveLang::Fr => "Effacer",
            ActiveLang::En => "Clear",
        }
    }

    pub fn eyedropper_canvas_hint(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "ЛКМ — закрепить и скопировать · ПКМ / Esc — выход",
            ActiveLang::De => "Linksklick: fixieren · Rechtsklick / Esc: beenden",
            ActiveLang::Es => "Clic izq.: fijar · Clic der. / Esc: salir",
            ActiveLang::Fr => "Clic G : verrouiller · Clic D / Échap : quitter",
            ActiveLang::En => "Left-click: pin & copy · Right-click / Esc: exit",
        }
    }

    pub fn toast_color_format_copied(self, val: &str) -> String {
        match self.lang {
            ActiveLang::Ru => format!("Скопировано: {val}"),
            ActiveLang::De => format!("Kopiert: {val}"),
            ActiveLang::Es => format!("Copiado: {val}"),
            ActiveLang::Fr => format!("Copié : {val}"),
            ActiveLang::En => format!("Copied: {val}"),
        }
    }

    pub fn tip_hist_log(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Логарифмическая шкала — лучше видны редкие тени и блики",
            ActiveLang::De => "Logarithmische Skala für feine Schatten und Lichter",
            ActiveLang::Es => "Escala logarítmica para ver mejor sombras y luces sutiles",
            ActiveLang::Fr => "Échelle logarithmique pour mieux voir ombres et hautes lumières",
            ActiveLang::En => "Logarithmic scale — reveals subtle shadows and highlights",
        }
    }

    pub fn tip_hist_expand(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Расширенный режим анализа гистограммы",
            ActiveLang::De => "Erweiterte Histogramm-Analyse umschalten",
            ActiveLang::Es => "Alternar modo expandido de histograma",
            ActiveLang::Fr => "Basculer la vue étendue de l'histogramme",
            ActiveLang::En => "Toggle expanded histogram analysis view",
        }
    }

    pub fn hist_expand_label(self, expanded: bool) -> &'static str {
        match (self.lang, expanded) {
            (ActiveLang::Ru, false) => "Шире",
            (ActiveLang::Ru, true) => "Сжать",
            (ActiveLang::De, false) => "Groß",
            (ActiveLang::De, true) => "Klein",
            (ActiveLang::Es, false) => "Ampliar",
            (ActiveLang::Es, true) => "Compacto",
            (ActiveLang::Fr, false) => "Étendre",
            (ActiveLang::Fr, true) => "Réduire",
            (ActiveLang::En, false) => "Expand",
            (ActiveLang::En, true) => "Compact",
        }
    }

    pub fn hist_hover_hint(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Наведите или выделите диапазон на графике",
            ActiveLang::De => "Fahren oder ziehen für Bereichsanalyse",
            ActiveLang::Es => "Pasa o arrastra sobre el gráfico para medir",
            ActiveLang::Fr => "Survolez ou glissez pour mesurer une plage",
            ActiveLang::En => "Hover to inspect · Drag to measure tone band",
        }
    }

    pub fn hist_level_readout(self, level: u8, pct_darker: f32) -> String {
        match self.lang {
            ActiveLang::Ru => format!("Уровень {level}/255 · ≤ {pct_darker:.0}% пикселей"),
            ActiveLang::De => format!("Wert {level}/255 · ≤ {pct_darker:.0}% Pixel"),
            ActiveLang::Es => format!("Nivel {level}/255 · ≤ {pct_darker:.0}% píxeles"),
            ActiveLang::Fr => format!("Niveau {level}/255 · ≤ {pct_darker:.0}% pixels"),
            ActiveLang::En => format!("Level {level}/255 · ≤ {pct_darker:.0}% pixels"),
        }
    }

    pub fn hist_range_readout(self, lo: u8, hi: u8, pct: f32) -> String {
        match self.lang {
            ActiveLang::Ru => format!("Диапазон {lo}–{hi}: {pct:.1}% кадра"),
            ActiveLang::De => format!("Bereich {lo}–{hi}: {pct:.1}% des Bildes"),
            ActiveLang::Es => format!("Rango {lo}–{hi}: {pct:.1}% de la imagen"),
            ActiveLang::Fr => format!("Plage {lo}–{hi} : {pct:.1}% de l'image"),
            ActiveLang::En => format!("Band {lo}–{hi}: {pct:.1}% of pixels"),
        }
    }

    pub fn row_median_luma(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Медиана яркости",
            ActiveLang::De => "Median-Helligkeit",
            ActiveLang::Es => "Mediana de brillo",
            ActiveLang::Fr => "Luminosité médiane",
            ActiveLang::En => "Median Luma",
        }
    }

    pub fn row_dynamic_range(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Динам. диапазон",
            ActiveLang::De => "Dynamikumfang",
            ActiveLang::Es => "Rango dinámico",
            ActiveLang::Fr => "Plage dynamique",
            ActiveLang::En => "Dynamic Range",
        }
    }

    pub fn row_channel_means(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Средние R · G · B",
            ActiveLang::De => "Mittel R · G · B",
            ActiveLang::Es => "Media R · G · B",
            ActiveLang::Fr => "Moyenne R · G · B",
            ActiveLang::En => "Mean R · G · B",
        }
    }

    // --- New Viewing Modes, Tools, Grid, Compare, Grading, Resize, Annotate, Slideshow ---
    pub fn menu_paste(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Вставить из буфера",
            ActiveLang::De => "Aus Zwischenablage einfügen",
            ActiveLang::Es => "Pegar desde portapapeles",
            ActiveLang::Fr => "Coller du presse-papiers",
            ActiveLang::En => "Paste from Clipboard",
        }
    }

    pub fn menu_always_on_top(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Поверх всех окон",
            ActiveLang::De => "Immer im Vordergrund",
            ActiveLang::Es => "Siempre visible",
            ActiveLang::Fr => "Toujours au premier plan",
            ActiveLang::En => "Always on Top",
        }
    }

    pub fn menu_grid_view(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Галерея папки (сетка)",
            ActiveLang::De => "Ordner-Rasteransicht",
            ActiveLang::Es => "Vista en cuadrícula",
            ActiveLang::Fr => "Galerie en grille",
            ActiveLang::En => "Folder Grid View",
        }
    }

    pub fn menu_compare(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сравнение «До / После»",
            ActiveLang::De => "Vorher/Nachher-Vergleich",
            ActiveLang::Es => "Comparar Antes / Después",
            ActiveLang::Fr => "Comparer Avant / Après",
            ActiveLang::En => "Split Compare",
        }
    }

    pub fn menu_slideshow(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Слайд-шоу",
            ActiveLang::De => "Diashow",
            ActiveLang::Es => "Presentación",
            ActiveLang::Fr => "Diaporama",
            ActiveLang::En => "Slideshow",
        }
    }

    pub fn menu_color_grade(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Цветокоррекция (GPU)",
            ActiveLang::De => "Farbkorrektur (GPU)",
            ActiveLang::Es => "Ajustes de color (GPU)",
            ActiveLang::Fr => "Couleurs (GPU)",
            ActiveLang::En => "Color Grading (GPU)",
        }
    }

    pub fn menu_annotate(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Аннотации и размытие",
            ActiveLang::De => "Anmerkungen & Unschärfe",
            ActiveLang::Es => "Anotaciones y desenfoque",
            ActiveLang::Fr => "Annotations et floutage",
            ActiveLang::En => "Annotate & Privacy Blur",
        }
    }

    pub fn menu_resize_convert(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Размер и сжатие…",
            ActiveLang::De => "Größe & Komprimierung…",
            ActiveLang::Es => "Redimensionar y comprimir…",
            ActiveLang::Fr => "Redimensionner et compresser…",
            ActiveLang::En => "Resize & Compress…",
        }
    }

    pub fn menu_favorite(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "В избранное",
            ActiveLang::De => "Favorit umschalten",
            ActiveLang::Es => "Favorito",
            ActiveLang::Fr => "Favori",
            ActiveLang::En => "Toggle Favorite",
        }
    }

    pub fn home_recent_title(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Недавние файлы",
            ActiveLang::De => "Zuletzt geöffnet",
            ActiveLang::Es => "Archivos recientes",
            ActiveLang::Fr => "Fichiers récents",
            ActiveLang::En => "Recent Files",
        }
    }

    pub fn home_paste_btn(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Вставить (Ctrl+V)",
            ActiveLang::De => "Einfügen (Ctrl+V)",
            ActiveLang::Es => "Pegar (Ctrl+V)",
            ActiveLang::Fr => "Coller (Ctrl+V)",
            ActiveLang::En => "Paste (Ctrl+V)",
        }
    }

    pub fn grid_title(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Галерея папки",
            ActiveLang::De => "Ordner-Galerie",
            ActiveLang::Es => "Galería de carpeta",
            ActiveLang::Fr => "Galerie du dossier",
            ActiveLang::En => "Folder Gallery",
        }
    }

    pub fn grid_search_placeholder(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Поиск файла…",
            ActiveLang::De => "Datei suchen…",
            ActiveLang::Es => "Buscar archivo…",
            ActiveLang::Fr => "Rechercher un fichier…",
            ActiveLang::En => "Filter by name…",
        }
    }

    pub fn grid_all(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Все",
            ActiveLang::De => "Alle",
            ActiveLang::Es => "Todos",
            ActiveLang::Fr => "Tous",
            ActiveLang::En => "All",
        }
    }

    pub fn grid_favorites(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Избранные",
            ActiveLang::De => "Favoriten",
            ActiveLang::Es => "Favoritos",
            ActiveLang::Fr => "Favoris",
            ActiveLang::En => "Favorites",
        }
    }

    pub fn grid_export_favorites(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Экспорт избранных…",
            ActiveLang::De => "Favoriten exportieren…",
            ActiveLang::Es => "Exportar favoritos…",
            ActiveLang::Fr => "Exporter les favoris…",
            ActiveLang::En => "Export Favorites…",
        }
    }

    pub fn sort_name_asc(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Имя А–Я",
            ActiveLang::De => "Name A–Z",
            ActiveLang::Es => "Nombre A–Z",
            ActiveLang::Fr => "Nom A–Z",
            ActiveLang::En => "Name A–Z",
        }
    }

    pub fn sort_date(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сначала новые",
            ActiveLang::De => "Neueste",
            ActiveLang::Es => "Más recientes",
            ActiveLang::Fr => "Plus récents",
            ActiveLang::En => "Newest",
        }
    }

    pub fn sort_size(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "По размеру",
            ActiveLang::De => "Größe",
            ActiveLang::Es => "Tamaño",
            ActiveLang::Fr => "Taille",
            ActiveLang::En => "Largest",
        }
    }

    pub fn grade_title(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Цветокоррекция",
            ActiveLang::De => "Farbkorrektur",
            ActiveLang::Es => "Ajustes de color",
            ActiveLang::Fr => "Correction couleur",
            ActiveLang::En => "Color Grading",
        }
    }

    pub fn grade_exposure(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Экспозиция",
            ActiveLang::De => "Belichtung",
            ActiveLang::Es => "Exposición",
            ActiveLang::Fr => "Exposition",
            ActiveLang::En => "Exposure",
        }
    }

    pub fn grade_contrast(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Контраст",
            ActiveLang::De => "Kontrast",
            ActiveLang::Es => "Contraste",
            ActiveLang::Fr => "Contraste",
            ActiveLang::En => "Contrast",
        }
    }

    pub fn grade_saturation(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Насыщенность",
            ActiveLang::De => "Sättigung",
            ActiveLang::Es => "Saturación",
            ActiveLang::Fr => "Saturation",
            ActiveLang::En => "Saturation",
        }
    }

    pub fn grade_temperature(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Температура",
            ActiveLang::De => "Temperatur",
            ActiveLang::Es => "Temperatura",
            ActiveLang::Fr => "Température",
            ActiveLang::En => "Temperature",
        }
    }

    pub fn grade_sharpness(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Резкость",
            ActiveLang::De => "Schärfe",
            ActiveLang::Es => "Nitidez",
            ActiveLang::Fr => "Netteté",
            ActiveLang::En => "Sharpness",
        }
    }

    pub fn grade_before_after(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Оригинал (удерж.)",
            ActiveLang::De => "Original (halten)",
            ActiveLang::Es => "Original (mantener)",
            ActiveLang::Fr => "Original (maintenir)",
            ActiveLang::En => "Hold Original",
        }
    }

    pub fn grade_save_copy(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сохранить копию…",
            ActiveLang::De => "Kopie speichern…",
            ActiveLang::Es => "Guardar copia…",
            ActiveLang::Fr => "Enregistrer une copie…",
            ActiveLang::En => "Save Copy…",
        }
    }

    pub fn resize_title(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Размер и сжатие",
            ActiveLang::De => "Größe & Komprimierung",
            ActiveLang::Es => "Redimensionar y comprimir",
            ActiveLang::Fr => "Redimensionner et compresser",
            ActiveLang::En => "Resize & Compress",
        }
    }

    pub fn resize_width(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Ширина (px)",
            ActiveLang::De => "Breite (px)",
            ActiveLang::Es => "Ancho (px)",
            ActiveLang::Fr => "Largeur (px)",
            ActiveLang::En => "Width (px)",
        }
    }

    pub fn resize_height(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Высота (px)",
            ActiveLang::De => "Höhe (px)",
            ActiveLang::Es => "Alto (px)",
            ActiveLang::Fr => "Hauteur (px)",
            ActiveLang::En => "Height (px)",
        }
    }

    pub fn resize_lock_aspect(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сохранять пропорции",
            ActiveLang::De => "Seitenverhältnis sperren",
            ActiveLang::Es => "Mantener proporción",
            ActiveLang::Fr => "Conserver les proportions",
            ActiveLang::En => "Lock aspect ratio",
        }
    }

    pub fn resize_quality(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Качество JPEG",
            ActiveLang::De => "JPEG-Qualität",
            ActiveLang::Es => "Calidad JPEG",
            ActiveLang::Fr => "Qualité JPEG",
            ActiveLang::En => "JPEG Quality",
        }
    }

    pub fn resize_estimated_size(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Итоговый размер",
            ActiveLang::De => "Geschätzte Größe",
            ActiveLang::Es => "Tamaño estimado",
            ActiveLang::Fr => "Taille estimée",
            ActiveLang::En => "Estimated size",
        }
    }

    pub fn ann_arrow(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Стрелка",
            ActiveLang::De => "Pfeil",
            ActiveLang::Es => "Flecha",
            ActiveLang::Fr => "Flèche",
            ActiveLang::En => "Arrow",
        }
    }

    pub fn ann_rect(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Рамка",
            ActiveLang::De => "Rahmen",
            ActiveLang::Es => "Marco",
            ActiveLang::Fr => "Cadre",
            ActiveLang::En => "Box",
        }
    }

    pub fn ann_highlight(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Маркер",
            ActiveLang::De => "Marker",
            ActiveLang::Es => "Resaltador",
            ActiveLang::Fr => "Surligneur",
            ActiveLang::En => "Marker",
        }
    }

    pub fn ann_blur(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Размытие",
            ActiveLang::De => "Verpixeln",
            ActiveLang::Es => "Difuminar",
            ActiveLang::Fr => "Flouter",
            ActiveLang::En => "Blur",
        }
    }

    pub fn ann_freehand(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Карандаш",
            ActiveLang::De => "Stift",
            ActiveLang::Es => "Lápiz",
            ActiveLang::Fr => "Crayon",
            ActiveLang::En => "Pen",
        }
    }

    pub fn btn_undo(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Отменить",
            ActiveLang::De => "Rückgängig",
            ActiveLang::Es => "Deshacer",
            ActiveLang::Fr => "Annuler",
            ActiveLang::En => "Undo",
        }
    }

    pub fn tip_save_frame(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сохранить текущий кадр в PNG",
            ActiveLang::De => "Aktuelles Bild als PNG speichern",
            ActiveLang::Es => "Guardar fotograma actual como PNG",
            ActiveLang::Fr => "Enregistrer l'image actuelle en PNG",
            ActiveLang::En => "Save current frame as PNG",
        }
    }

    pub fn compare_hint(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Потяните шторку для сравнения · Esc — выход",
            ActiveLang::De => "Trennlinie ziehen zum Vergleichen · Esc: beenden",
            ActiveLang::Es => "Arrastra la línea para comparar · Esc: salir",
            ActiveLang::Fr => "Glissez la ligne pour comparer · Échap : quitter",
            ActiveLang::En => "Drag divider to compare · Esc to exit",
        }
    }

    pub fn slideshow_label(self, secs: f32) -> String {
        match self.lang {
            ActiveLang::Ru => format!("Слайд-шоу · {:.0}с", secs),
            ActiveLang::De => format!("Diashow · {:.0}s", secs),
            ActiveLang::Es => format!("Presentación · {:.0}s", secs),
            ActiveLang::Fr => format!("Diaporama · {:.0}s", secs),
            ActiveLang::En => format!("Slideshow · {:.0}s", secs),
        }
    }

    pub fn menu_close_image(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Закрыть изображение",
            ActiveLang::De => "Bild schließen",
            ActiveLang::Es => "Cerrar imagen",
            ActiveLang::Fr => "Fermer l'image",
            ActiveLang::En => "Close Image",
        }
    }

    pub fn menu_remove_clipboard(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Убрать из просмотра",
            ActiveLang::De => "Aus Ansicht entfernen",
            ActiveLang::Es => "Quitar de la vista",
            ActiveLang::Fr => "Retirer de la vue",
            ActiveLang::En => "Dismiss Clipboard Image",
        }
    }

    pub fn menu_save_as(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сохранить как…",
            ActiveLang::De => "Speichern unter…",
            ActiveLang::Es => "Guardar como…",
            ActiveLang::Fr => "Enregistrer sous…",
            ActiveLang::En => "Save As…",
        }
    }

    pub fn toast_clipboard_removed(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Изображение из буфера убрано",
            ActiveLang::De => "Zwischenablage-Bild entfernt",
            ActiveLang::Es => "Imagen del portapapeles quitada",
            ActiveLang::Fr => "Image du presse-papiers retirée",
            ActiveLang::En => "Clipboard image dismissed",
        }
    }

    pub fn toast_clipboard_not_on_disk(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Изображение только в памяти — нажмите Ctrl+S, чтобы сохранить файл",
            ActiveLang::De => "Bild ist nur im Speicher — Ctrl+S zum Speichern",
            ActiveLang::Es => "La imagen está en memoria — pulsa Ctrl+S para guardarla",
            ActiveLang::Fr => "Image en mémoire uniquement — Ctrl+S pour enregistrer",
            ActiveLang::En => "Image is in memory — press Ctrl+S to save it to disk",
        }
    }

    // --- Compare Modes & Crisp Tooltips for All Studio Controls ---
    pub fn compare_mode_before_after(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "До / После",
            ActiveLang::De => "Vorher / Nachher",
            ActiveLang::Es => "Antes / Después",
            ActiveLang::Fr => "Avant / Après",
            ActiveLang::En => "Before / After",
        }
    }

    pub fn compare_mode_two_files(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Два файла",
            ActiveLang::De => "Zwei Dateien",
            ActiveLang::Es => "Dos archivos",
            ActiveLang::Fr => "Deux fichiers",
            ActiveLang::En => "Two Files",
        }
    }

    pub fn compare_badge_after(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "После",
            ActiveLang::De => "Nachher",
            ActiveLang::Es => "Después",
            ActiveLang::Fr => "Après",
            ActiveLang::En => "After",
        }
    }

    pub fn compare_badge_before(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Оригинал",
            ActiveLang::De => "Original",
            ActiveLang::Es => "Original",
            ActiveLang::Fr => "Original",
            ActiveLang::En => "Original",
        }
    }

    pub fn tip_compare_before_after(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сравнить текущее изображение с его оригиналом (слева — изменения, справа — оригинал)",
            ActiveLang::De => "Aktuelles Bild mit dem Original vergleichen (links bearbeitet, rechts Original)",
            ActiveLang::Es => "Comparar la imagen actual con su original (izquierda editada, derecha original)",
            ActiveLang::Fr => "Comparer l'image actuelle avec l'original (gauche modifiée, droite originale)",
            ActiveLang::En => "Compare current image edits (left) against its untouched original (right)",
        }
    }

    pub fn tip_compare_two_files(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сравнить два разных файла из папки шторкой",
            ActiveLang::De => "Zwei verschiedene Dateien aus dem Ordner vergleichen",
            ActiveLang::Es => "Comparar dos archivos diferentes de la carpeta",
            ActiveLang::Fr => "Comparer deux fichiers différents du dossier",
            ActiveLang::En => "Compare two different images from the current folder",
        }
    }

    pub fn tip_grade_hold_original(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Удерживайте кнопку мыши, чтобы увидеть оригинал без цветокоррекции",
            ActiveLang::De => "Gedrückt halten, um das unbearbeitete Original zu sehen",
            ActiveLang::Es => "Mantén pulsado para ver el original sin ajustes",
            ActiveLang::Fr => "Maintenir appuyé pour voir l'original sans retouche",
            ActiveLang::En => "Hold mouse button to preview the untouched original",
        }
    }

    pub fn tip_grade_save(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сохранить копию с применённой цветокоррекцией (оригинал не изменится)",
            ActiveLang::De => "Bearbeitete Kopie speichern (Original bleibt unverändert)",
            ActiveLang::Es => "Guardar copia con ajustes (el original no cambia)",
            ActiveLang::Fr => "Enregistrer une copie retouchée (l'original reste intact)",
            ActiveLang::En => "Save a graded copy without modifying the original file",
        }
    }

    pub fn tip_grade_split(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Включить шторку «До / После» прямо на изображении (M)",
            ActiveLang::De => "Vorher/Nachher-Trennlinie auf dem Bild einblenden (M)",
            ActiveLang::Es => "Activar cortina Antes / Después sobre la imagen (M)",
            ActiveLang::Fr => "Activer le rideau Avant / Après sur l'image (M)",
            ActiveLang::En => "Toggle interactive Before / After split curtain (M)",
        }
    }

    pub fn tip_grid_all(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Показать все изображения в папке",
            ActiveLang::De => "Alle Bilder im Ordner anzeigen",
            ActiveLang::Es => "Mostrar todas las imágenes de la carpeta",
            ActiveLang::Fr => "Afficher toutes les images du dossier",
            ActiveLang::En => "Show all images in folder",
        }
    }

    pub fn tip_grid_favorites(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Показать только отмеченные звёздочкой (P)",
            ActiveLang::De => "Nur favorisierte Bilder anzeigen (P)",
            ActiveLang::Es => "Mostrar solo favoritas marcadas con estrella (P)",
            ActiveLang::Fr => "Afficher uniquement les favoris (P)",
            ActiveLang::En => "Show only starred favorite images (P)",
        }
    }

    pub fn tip_grid_export_favs(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Скопировать все избранные файлы в выбранную папку",
            ActiveLang::De => "Alle Favoriten in einen Zielordner kopieren",
            ActiveLang::Es => "Copiar todos los favoritos a una carpeta",
            ActiveLang::Fr => "Copier tous les favoris vers un dossier",
            ActiveLang::En => "Copy all favorited files to a chosen folder",
        }
    }

    pub fn tip_sort_name(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сортировать файлы по имени",
            ActiveLang::De => "Nach Dateinamen sortieren",
            ActiveLang::Es => "Ordenar por nombre",
            ActiveLang::Fr => "Trier par nom",
            ActiveLang::En => "Sort files by name",
        }
    }

    pub fn tip_sort_date(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сортировать по дате изменения (новые первыми)",
            ActiveLang::De => "Nach Änderungsdatum sortieren (neueste zuerst)",
            ActiveLang::Es => "Ordenar por fecha (más recientes primero)",
            ActiveLang::Fr => "Trier par date (plus récents d'abord)",
            ActiveLang::En => "Sort by modified date (newest first)",
        }
    }

    pub fn tip_sort_size(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сортировать по размеру файла (большие первыми)",
            ActiveLang::De => "Nach Dateigröße sortieren (größte zuerst)",
            ActiveLang::Es => "Ordenar por tamaño de archivo (mayores primero)",
            ActiveLang::Fr => "Trier par taille (plus volumineux d'abord)",
            ActiveLang::En => "Sort by file size (largest first)",
        }
    }

    pub fn tip_ann_arrow(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Нарисовать стрелку — потяните мышью по изображению",
            ActiveLang::De => "Pfeil zeichnen — auf dem Bild ziehen",
            ActiveLang::Es => "Dibujar flecha — arrastra sobre la imagen",
            ActiveLang::Fr => "Tracer une flèche — glisser sur l'image",
            ActiveLang::En => "Draw an arrow — drag across the image",
        }
    }

    pub fn tip_ann_rect(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Выделить область прямоугольной рамкой",
            ActiveLang::De => "Bereich mit einem Rahmen markieren",
            ActiveLang::Es => "Resaltar un área con un recuadro",
            ActiveLang::Fr => "Encadrer une zone avec un rectangle",
            ActiveLang::En => "Draw a rectangular highlight frame",
        }
    }

    pub fn tip_ann_highlight(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Полупрозрачный маркер для выделения текста или деталей",
            ActiveLang::De => "Halbtransparenter Marker zum Hervorheben",
            ActiveLang::Es => "Resaltador semitransparente para texto o detalles",
            ActiveLang::Fr => "Surligneur translucide pour mettre en évidence",
            ActiveLang::En => "Translucent highlighter for text or areas",
        }
    }

    pub fn tip_ann_blur(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Скрыть личные данные мозаичным размытием (лица, пароли, номера)",
            ActiveLang::De => "Sensible Daten per Mosaik-Unschärfe unkenntlich machen",
            ActiveLang::Es => "Ocultar datos sensibles con mosaico pixelado",
            ActiveLang::Fr => "Masquer les données sensibles par mosaïque floue",
            ActiveLang::En => "Hide sensitive details with opaque privacy pixelation",
        }
    }

    pub fn tip_ann_freehand(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Свободное рисование карандашом от руки",
            ActiveLang::De => "Freihand zeichnen",
            ActiveLang::Es => "Dibujo libre a mano alzada",
            ActiveLang::Fr => "Dessin à main levée",
            ActiveLang::En => "Freehand pen drawing",
        }
    }

    pub fn tip_ann_copy(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Скопировать изображение с аннотациями в буфер обмена (Ctrl+C)",
            ActiveLang::De => "Bild mit Anmerkungen in die Zwischenablage kopieren (Ctrl+C)",
            ActiveLang::Es => "Copiar imagen anotada al portapapeles (Ctrl+C)",
            ActiveLang::Fr => "Copier l'image annotée dans le presse-papiers (Ctrl+C)",
            ActiveLang::En => "Copy annotated image to clipboard (Ctrl+C)",
        }
    }

    pub fn tip_ann_save(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сохранить копию с аннотациями и размытием на диск",
            ActiveLang::De => "Kopie mit Anmerkungen und Unschärfe speichern",
            ActiveLang::Es => "Guardar copia con anotaciones y desenfoque",
            ActiveLang::Fr => "Enregistrer une copie avec annotations et floutage",
            ActiveLang::En => "Save annotated copy to disk (original untouched)",
        }
    }

    pub fn tip_ann_clear(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Удалить все нарисованные аннотации",
            ActiveLang::De => "Alle Anmerkungen löschen",
            ActiveLang::Es => "Borrar todas las anotaciones",
            ActiveLang::Fr => "Effacer toutes les annotations",
            ActiveLang::En => "Clear all annotations",
        }
    }

    pub fn tip_resize_save(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сохранить сжатую копию с новыми размерами",
            ActiveLang::De => "Skalierte und komprimierte Kopie speichern",
            ActiveLang::Es => "Guardar copia redimensionada y comprimida",
            ActiveLang::Fr => "Enregistrer la copie redimensionnée et compressée",
            ActiveLang::En => "Save resized and compressed copy to disk",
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
            ActiveLang::Ru => "Как сглаживаются пиксели при зуме: «Пиксельный» — без размытия для пиксель-арта, «Быстрый» — лёгкое сглаживание с минимальной нагрузкой на GPU, «Плавный» — лучший баланс для большинства фото, «Чёткий» — максимум мелких деталей.",
            ActiveLang::De => "Kantenglättung beim Zoomen: „Pixel“ ohne Weichzeichnung für Pixel-Art, „Schnell“ besonders leicht für die GPU, „Glatt“ als beste Balance für Fotos, „Scharf“ für maximale Details.",
            ActiveLang::Es => "Suavizado al hacer zoom: «Píxel» sin desenfoque para pixel art, «Rápido» muy ligero para la GPU, «Suave» equilibrado para fotos, «Nítido» para máximo detalle.",
            ActiveLang::Fr => "Lissage lors du zoom : « Pixel » net pour le pixel art, « Rapide » très léger pour le GPU, « Fluide » équilibré pour les photos, « Net » pour un maximum de détails.",
            ActiveLang::En => "Controls pixel smoothing when zooming: Pixel preserves raw edges for pixel art, Fast uses lightweight low-GPU smoothing, Smooth gives the best balance for photos, and Sharp maximizes fine detail.",
        }
    }

    pub fn topic_interface(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Интерфейс и внешний вид",
            ActiveLang::De => "Oberfläche & Design",
            ActiveLang::Es => "Interfaz y apariencia",
            ActiveLang::Fr => "Interface et apparence",
            ActiveLang::En => "Interface & Appearance",
        }
    }

    pub fn topic_image_quality(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Изображение и прозрачность",
            ActiveLang::De => "Bildqualität & Transparenz",
            ActiveLang::Es => "Imagen y transparencia",
            ActiveLang::Fr => "Image et transparence",
            ActiveLang::En => "Image & Transparency",
        }
    }

    pub fn topic_updates_system(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Обновления и система",
            ActiveLang::De => "Updates & System",
            ActiveLang::Es => "Actualizaciones y sistema",
            ActiveLang::Fr => "Mises à jour et système",
            ActiveLang::En => "Updates & System",
        }
    }

    pub fn settings_search_placeholder(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Поиск по настройкам…",
            ActiveLang::De => "Einstellungen durchsuchen…",
            ActiveLang::Es => "Buscar ajustes…",
            ActiveLang::Fr => "Rechercher un paramètre…",
            ActiveLang::En => "Search settings…",
        }
    }

    pub fn settings_search_empty(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "По этому запросу настройки не найдены",
            ActiveLang::De => "Keine passenden Einstellungen gefunden",
            ActiveLang::Es => "No se encontraron ajustes",
            ActiveLang::Fr => "Aucun paramètre trouvé",
            ActiveLang::En => "No matching settings found",
        }
    }

    pub fn settings_search_clear(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Сбросить поиск",
            ActiveLang::De => "Suche leeren",
            ActiveLang::Es => "Limpiar búsqueda",
            ActiveLang::Fr => "Effacer la recherche",
            ActiveLang::En => "Clear search",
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

    pub fn btn_redo(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Повторить",
            ActiveLang::De => "Wiederholen",
            ActiveLang::Es => "Rehacer",
            ActiveLang::Fr => "Rétablir",
            ActiveLang::En => "Redo",
        }
    }

    pub fn tip_undo(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Отменить последнее действие (Ctrl+Z)",
            ActiveLang::De => "Letzte Änderung rückgängig (Ctrl+Z)",
            ActiveLang::Es => "Deshacer último cambio (Ctrl+Z)",
            ActiveLang::Fr => "Annuler la dernière action (Ctrl+Z)",
            ActiveLang::En => "Undo last edit (Ctrl+Z)",
        }
    }

    pub fn tip_redo(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Повторить отменённое действие (Ctrl+Y)",
            ActiveLang::De => "Änderung wiederherstellen (Ctrl+Y)",
            ActiveLang::Es => "Rehacer cambio deshecho (Ctrl+Y)",
            ActiveLang::Fr => "Rétablir l'action annulée (Ctrl+Y)",
            ActiveLang::En => "Redo undone edit (Ctrl+Y)",
        }
    }

    pub fn toast_undone(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Действие отменено",
            ActiveLang::De => "Rückgängig gemacht",
            ActiveLang::Es => "Acción deshecha",
            ActiveLang::Fr => "Action annulée",
            ActiveLang::En => "Undone",
        }
    }

    pub fn toast_redone(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Действие повторено",
            ActiveLang::De => "Wiederhergestellt",
            ActiveLang::Es => "Acción rehecha",
            ActiveLang::Fr => "Action rétablie",
            ActiveLang::En => "Redone",
        }
    }

    pub fn zoom_mode_fit(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "По экрану",
            ActiveLang::De => "Einpassen",
            ActiveLang::Es => "Ajustar",
            ActiveLang::Fr => "Ajuster",
            ActiveLang::En => "Fit",
        }
    }

    pub fn zoom_mode_fill(self) -> &'static str {
        match self.lang {
            ActiveLang::Ru => "Заполнить",
            ActiveLang::De => "Füllen",
            ActiveLang::Es => "Rellenar",
            ActiveLang::Fr => "Remplir",
            ActiveLang::En => "Fill",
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
            "Undo / Redo image edits" => "Отменить / повторить действия с изображением",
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
