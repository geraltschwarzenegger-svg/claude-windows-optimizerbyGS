# Exovance · карта проекта для новых чатов

[Скачать ZIP с графами и исходниками Studio для чтения](https://raw.githubusercontent.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/feat/studio-native-seven/docs/graphify/Exovance-Graphify.zip) · [SHA-256 архива](docs/graphify/Exovance-Graphify.zip.sha256) · [Контекст одним TXT](docs/graphify/EXOVANCE-CONTEXT.txt)

**Для передачи в новый чат** прикрепите ZIP или TXT и добавьте свою задачу к [первому сообщению](docs/graphify/FIRST-MESSAGE.txt). [Начать чтение](docs/graphify/START-HERE.md) можно без скачивания. Это срез кода `84f19c02` из отдельной ветки `feat/studio-native-seven` на основе `exovance-studio-v0.2.3`. В нём нет автоматической синхронизации с другими чатами.

**Для просмотра на компьютере** распакуйте ZIP и откройте `docs/graphify/Navigator.html`. Найдите «Профиль LLC», затем нажмите `apply_v5()` и `execute()`. Из узла можно перейти к соседям, к сценариям или к фрагменту кода Studio. Кнопка браузера «Назад» возвращает предыдущую страницу. Для перехода на GitHub понадобится сеть.

| Материалы | Содержание |
|---|---|
| [Решения и история](docs/graphify/DECISIONS.md) | Условия задачи, различия проектов, IRQ, MSI, USB, Realtek, профили |
| [Карта интерфейса](docs/graphify/routes.json) | 69 элементов референса и 12 сценариев Studio. Состояние, операция, подтверждение и точки проверки в Rust |
| [Studio](docs/graphify/MODULES.md) | 30 карточек, 1 227 узлов, 3 572 связи |
| [Device Tweaker](docs/graphify/DEVICE-TWEAKER.md) | Отдельный проект C#, 1 692 узла, 5 320 связей |
| [Весь репозиторий](docs/graphify/REPOSITORY.md) | 5 357 узлов, 15 628 связей. Охват частично пересекается с двумя другими графами |
| [Результаты Windows](docs/graphify/QA.md) | EXE, 104 теста, демопроверка и 8 снимков |
| [Следующая итерация](docs/graphify/NEXT.md) | Проверки на оборудовании, открытые вопросы и ограничения |

Graphify 0.9.120 анализировал код локально в режиме code-only. Тексты и снимки добавлены отдельно. Связи INFERRED следует проверять по исходникам. [Формат и пересборка](docs/graphify/FORMAT.md).
