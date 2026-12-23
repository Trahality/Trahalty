# Device Battery Monitor — облачная сборка EXE

Этот вариант позволяет собрать Windows EXE на GitHub Actions: Rust и компилятор устанавливаются на сервере GitHub, на ПК пользователя ничего ставить не нужно.

## Как получить EXE

1. Создайте новый пустой репозиторий на GitHub (например, `device-battery-monitor`).
2. Распакуйте этот архив на компьютере.
3. Откройте репозиторий на GitHub → **Add file → Upload files**.
4. Загрузите содержимое папки `Device-Battery-Monitor` (включая скрытую папку `.github`). Важно: в корне репозитория должны лежать `Cargo.toml`, `src/` и `.github/workflows/build-windows.yml`.
5. Нажмите **Commit changes**.
6. Откройте вкладку **Actions**. Запустится workflow **Build Windows EXE**.
7. Дождитесь зелёной галочки, откройте завершённый запуск и скачайте artifact `DeviceBatteryMonitor-Windows-x64`.
8. Распакуйте скачанный ZIP. Внутри будет `DeviceBatteryMonitor.exe`.

Можно также запустить вручную: Actions → Build Windows EXE → Run workflow.

## Что в этой версии

- Модуль ATTACK SHARK R11 ULTRA перенесён из предоставленного MIT-проекта.
- Модуль обнаружения HID-интерфейса IO Graphite 2 FE (`10D6:4801`).
- Для наушников процент заряда пока не декодирован. Приложение не подставляет случайные значения.

## Важно

Это сборка x64 для Windows 11. GitHub Actions должен успешно завершить компиляцию; если появится ошибка, пришлите лог шага Build — поправим workflow/исходники. Не запускайте EXE, если Windows показывает неожиданный издатель или предупреждение; можно проверить SHA256 из `sha256.txt`.
