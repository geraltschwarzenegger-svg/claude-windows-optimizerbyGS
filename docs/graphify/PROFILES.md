# Встроенные данные и форматы

Файлы из bundle.rs проверены по срезу исходников. Контрольные суммы относятся к ресурсам, а не к текущим настройкам ПК.

| Файл | Байт | SHA-256 |
|---|---:|---|
| [POWER-PLAN/LLC_Balanced.pow](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/POWER-PLAN/LLC_Balanced.pow) | 12288 | `fb280575b4ea12e01ce17fcdb8f2d9615ee7f412ed1e789acbdc342006382107` |
| [POWER-PLAN/LLC_Ultimate.pow](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/POWER-PLAN/LLC_Ultimate.pow) | 8192 | `e7754c73e3ec2990ada7b851a37bbb9599c715b6c2b1d394eefebf8045a0a243` |
| [Resources/NVIDIA-PROFILE-INSPECTOR/LLC-OPTIMIZED-V5.nip](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Resources/NVIDIA-PROFILE-INSPECTOR/LLC-OPTIMIZED-V5.nip) | 27341 | `b786542e4d1909298b95ebef1287c49e63c9bb89847e4741c24ebb9e7e53295a` |
| [POWER-PLAN/EXOVANCE.pow](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/POWER-PLAN/EXOVANCE.pow) | 32768 | `eee89f3bbe84ec384772e41a8df1ffd95fb8d0409e178e97d992f099d6261282` |
| [POWER-PLAN/arsenza.pow](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/POWER-PLAN/arsenza.pow) | 24576 | `6d5ad93a9519c78bbaa20cc7f5a6985d1acb6a1ca6c26338f699553c7d38ed5e` |

## Что означает каждый формат

- **NIP**. Встроенный LLC-OPTIMIZED-V5.nip выбирает Base Profile. Из 114 записей 111 имеют тип DWORD, 78 идентификаторов в публичном списке. Дополнительная фильтрация зависит от текущего драйвера, устройства и пользовательского выбора. Значения из нераспознанных записей автоматически не применяются.
- **POW**. LLC_Balanced.pow и LLC_Ultimate.pow — отдельные планы, не AC overlay и не старый рецепт Balanced из CMD. До активации проверяются текущий GUID и экспорт. Совпадающая ранее импортированная схема сохраняет настройки. Для проверки конкретных AC/DC используйте редактор и сравнение.
- **PcProfile**. Схема 2. Снимок целей и привязок устройств. Для старого профиля нельзя угадывать отсутствующие идентификаторы. Не путать с резервной копией реестра.
- **BackupSnapshot**. Форматы 1 и 2. В v2 есть ожидаемая операция, по которой можно определить стороннее изменение. В v1 такой проверки нет. Отсутствие значения отличается от DWORD 0.
- **nvidia-v5-pending.json**. Одно незавершённое восстановление у текущего пользователя. Учитываются версия драйвера и источник значения. При конфликте сверить параметры вручную, не стирать файл для обхода блокировки.
- **Отчёт диагностики и список Run**. Основание для сравнения, не команды записи. Не отправлять необработанный отчёт в публичный репозиторий.

## Индекс публичных параметров V5

Ниже приведены имена констант из Rust без значений профиля. Проверка конкретного компьютера выполняется заново.

- `PS_SHADERDISKCACHE`
- `PS_TEXFILTER_NO_NEG_LODBIAS`
- `PS_TEXFILTER_DISABLE_TRILIN_SLOPE`
- `VSYNCTEARCONTROL`
- `AUTO_LODBIASADJUST`
- `REFRESH_RATE_OVERRIDE`
- `AO_MODE_ACTIVE`
- `AO_MODE`
- `PRERENDERLIMIT`
- `PS_TEXFILTER_BILINEAR_IN_ANISO`
- `MAXWELL_B_SAMPLE_INTERLEAVE`
- `VSYNCMODE`
- `SET_VAB_DATA`
- `PS_SHADERDISKCACHE_MAX_SIZE`
- `QUALITY_ENHANCEMENTS`
- `PS_TEXFILTER_ANISO_OPTS2`
- `VRPRERENDERLIMIT`
- `VSYNCSMOOTHAFR`
- `ANISO_MODE_LEVEL`
- `MCSFRSHOWSPLIT`
- `SLI_PREDEFINED_MODE`
- `SLI_PREDEFINED_MODE_DX10`
- `SLI_RENDERING_MODE`
- `SLI_GPU_COUNT`
- `SLI_PREDEFINED_GPU_COUNT`
- `SLI_PREDEFINED_GPU_COUNT_DX10`
- `FXAA_ALLOW`
- `ANSEL_ALLOW`
- `PREVENT_UI_AF_OVERRIDE`
- `NV_QUALITY_UPSCALING`
- `APPLICATION_PROFILE_NOTIFICATION_TIMEOUT`
- `PREFERRED_PSTATE`
- `CPL_HIDDEN_PROFILE`
- `FXAA_ENABLE`
- `ANSEL_ENABLE`
- `AA_MODE_SELECTOR_SLIAA`
- `AA_MODE_GAMMACORRECTION`
- `AA_MODE_SELECTOR`
- `FRL_FPS`
- `VRRFEATUREINDICATOR`
- `PHYSXINDICATOR`
- `VRRREQUESTSTATE`
- `VRROVERLAYINDICATOR`
- `LATENCY_INDICATOR_AUTOALIGN`
- `VRR_APP_OVERRIDE_REQUEST_STATE`
- `VSYNCVRRCONTROL`
- `VRR_APP_OVERRIDE`
- `ANISO_MODE_SELECTOR`
- `AA_MODE_REPLAY`
- `AA_MODE_METHOD`
- `AA_BEHAVIOR_FLAGS`
- `SHIM_MCCOMPAT`
- `SHIM_RENDERING_MODE`
- `SHIM_RENDERING_OPTIONS`
- `AA_MODE_ALPHATOCOVERAGE`
- `WKS_STEREO_DONGLE_SUPPORT`
- `WKS_STEREO_SWAP_MODE`
- `VRR_MODE`
- `WKS_STEREO_SUPPORT`
- `WKS_API_STEREO_EYES_EXCHANGE`
- `WKS_API_STEREO_MODE`
- `OGL_FORCE_BLIT`
- `OGL_TMON_LEVEL`
- `OGL_FORCE_STEREO`
- `OGL_DEFAULT_SWAP_INTERVAL`
- `OGL_OVERLAY_SUPPORT`
- `OGL_CPL_GDI_COMPATIBILITY`
- `OGL_QUALITY_ENHANCEMENTS`
- `OGL_AA_LINE_GAMMA`
- `OGL_MAX_FRAMES_ALLOWED`
- `OGL_DEEP_COLOR_SCANOUT`
- `OGL_OVERLAY_PIXEL_TYPE`
- `OGL_EVENT_LOG_SEVERITY_THRESHOLD`
- `OGL_SINGLE_BACKDEPTH_BUFFER`
- `OGL_THREAD_CONTROL`
- `OGL_CPL_PREFER_DXPRESENT`
- `OGL_TRIPLE_BUFFER`
- `OGL_EXTENSION_STRING_VERSION`
