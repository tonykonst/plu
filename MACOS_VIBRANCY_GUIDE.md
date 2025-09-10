# macOS Native Vibrancy Guide

## Обзор

Приложение Pluely использует нативный macOS vibrancy эффект через библиотеку `window-vibrancy`. Это обеспечивает настоящий системный blur эффект, такой же как у Dock macOS.

## Техническая реализация

### Rust (Backend)
- **`window-vibrancy = "0.6"`** - Специальная библиотека для Tauri
- **`NSVisualEffectMaterial::HudWindow`** - Нативный материал macOS
- **`NSVisualEffectState::Active`** - Активное состояние эффекта

### Конфигурация Tauri
```json
{
  "app": {
    "macOSPrivateApi": true,
    "windows": [{
      "transparent": true,
      "decorations": false
    }]
  }
}
```

### React (Frontend)
```tsx
import { MacOSBlur } from "./components/ui/macos-blur";

<MacOSBlur className="w-full flex flex-row items-center gap-2 p-2">
  {/* Ваш контент */}
</MacOSBlur>
```

## CSS стили

### Основные классы
```css
.macos-vibrancy {
  background: transparent;
  border: none;
  box-shadow: none;
}

.macos-vibrancy-content {
  color: var(--foreground);
  text-shadow: 0 1px 2px rgba(0, 0, 0, 0.1);
}
```

### Темная тема
```css
.dark .macos-vibrancy-content {
  text-shadow: 0 1px 2px rgba(0, 0, 0, 0.3);
}
```

## Преимущества

- ✅ **Нативная производительность** - Аппаратное ускорение
- ✅ **Системная интеграция** - Автоматическая адаптация к теме
- ✅ **Элегантный вид** - Как у нативных macOS приложений
- ✅ **Оптимальная читаемость** - Автоматические тени для текста

## Использование

Компонент `MacOSBlur` автоматически применяет нативный vibrancy эффект. Просто оберните ваш контент в этот компонент:

```tsx
<MacOSBlur className="ваши-стили">
  <div>Ваш контент здесь</div>
</MacOSBlur>
```

Эффект работает только на macOS и требует:
- `"transparent": true` в конфигурации окна
- `"macOSPrivateApi": true` в конфигурации приложения
- Библиотеку `window-vibrancy` в зависимостях
