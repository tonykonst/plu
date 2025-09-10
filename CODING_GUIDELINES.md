# Правила разработки для проекта Pluely

## Основные принципы

### 🚫 КРИТИЧЕСКИ ВАЖНЫЕ ЗАПРЕТЫ
1. **НЕ ПЕРЕУСЛОЖНЯЙТЕ** - всегда выбирайте простое решение
2. **НЕ ИЗОБРЕТАЙТЕ ВЕЛОСИПЕД** - проверяйте официальные источники и существующие решения
3. **НЕ РЕАЛИЗУЙТЕ ЛИШНИЙ ФУНКЦИОНАЛ** - только то, что явно запрошено
4. **НЕ ИСПОЛЬЗУЙТЕ МОКИ** - только реальные данные и API

### ✅ ОБЯЗАТЕЛЬНЫЕ ПРАВИЛА
1. **Исследование перед реализацией** - всегда ищите готовые решения
2. **Следование архитектуре проекта** - используйте существующие паттерны
3. **Типизация** - строгая типизация TypeScript
4. **Производительность** - оптимизация с первого дня

## Правила написания кода

### 1. Исследование и планирование

#### Перед началом работы:
```bash
# 1. Проверьте официальную документацию
- Tauri: https://tauri.app/
- React: https://react.dev/
- Radix UI: https://www.radix-ui.com/
- Tailwind CSS: https://tailwindcss.com/

# 2. Поиск существующих решений
- GitHub: поиск похожих реализаций
- Stack Overflow: проверка best practices
- npm: поиск готовых библиотек
```

#### Алгоритм принятия решений:
1. **Есть ли готовое решение?** → Используйте его
2. **Можно ли упростить?** → Упростите
3. **Нужно ли это вообще?** → Убедитесь в необходимости

### 2. Структура файлов и организация

#### Следование существующей структуре:
```
src/
├── components/           # React компоненты
│   ├── [feature]/       # Группировка по функциональности
│   │   ├── index.tsx    # Главный компонент
│   │   ├── [subcomponent].tsx
│   │   └── types.ts     # Локальные типы
├── hooks/               # Кастомные хуки
├── lib/                 # Утилиты и сервисы
├── types/               # Глобальные типы
└── contexts/            # React контексты
```

#### Правила именования:
- **Компоненты**: PascalCase (`UserSettings.tsx`)
- **Хуки**: camelCase с префиксом `use` (`useUserSettings.ts`)
- **Утилиты**: camelCase (`formatDate.ts`)
- **Типы**: PascalCase (`UserSettingsType`)

### 3. TypeScript правила

#### Обязательная типизация:
```typescript
// ✅ Хорошо - строгая типизация
interface UserSettings {
  theme: 'light' | 'dark' | 'system';
  notifications: boolean;
  language: string;
}

const useUserSettings = (): UserSettings => {
  // реализация
};

// ❌ Плохо - any типы
const useUserSettings = (): any => {
  // реализация
};
```

#### Использование существующих типов:
```typescript
// ✅ Используйте типы из проекта
import { TYPE_PROVIDER, ChatMessage } from '@/types';

// ❌ Не создавайте дублирующие типы
interface MyProvider { /* дублирует TYPE_PROVIDER */ }
```

### 4. React компоненты

#### Структура компонента:
```typescript
// ✅ Правильная структура
import React, { useState, useCallback } from 'react';
import { useApp } from '@/contexts';
import { Button } from '@/components/ui';

interface ComponentProps {
  title: string;
  onSave: (data: any) => void;
}

export const MyComponent: React.FC<ComponentProps> = ({ 
  title, 
  onSave 
}) => {
  const { systemPrompt } = useApp();
  const [isLoading, setIsLoading] = useState(false);

  const handleSave = useCallback(async () => {
    setIsLoading(true);
    try {
      await onSave(data);
    } finally {
      setIsLoading(false);
    }
  }, [onSave]);

  return (
    <div className="space-y-4">
      <h2 className="text-lg font-semibold">{title}</h2>
      <Button onClick={handleSave} disabled={isLoading}>
        {isLoading ? 'Saving...' : 'Save'}
      </Button>
    </div>
  );
};
```

#### Правила использования хуков:
```typescript
// ✅ Используйте существующие хуки
const { selectedAIProvider, setSystemPrompt } = useApp();
const { resizeWindow } = useWindowResize();

// ✅ Создавайте кастомные хуки для сложной логики
const useMyFeature = () => {
  const [state, setState] = useState();
  
  const updateState = useCallback((newState) => {
    setState(newState);
  }, []);

  return { state, updateState };
};
```

### 5. Стилизация (Tailwind CSS)

#### Использование дизайн-системы:
```typescript
// ✅ Используйте CSS переменные проекта
<div className="bg-background text-foreground border-border">
  <Button className="bg-primary text-primary-foreground">
    Primary Button
  </Button>
</div>

// ✅ Следуйте существующим паттернам
<div className="space-y-4 p-4">
  <h2 className="text-lg font-semibold">Title</h2>
  <p className="text-muted-foreground">Description</p>
</div>
```

#### Темная тема:
```typescript
// ✅ Автоматическая поддержка тем
<div className="bg-card text-card-foreground">
  Content
</div>

// ❌ Не хардкодьте цвета
<div className="bg-white text-black dark:bg-black dark:text-white">
  Content
</div>
```

### 6. Работа с API и данными

#### Использование существующих сервисов:
```typescript
// ✅ Используйте готовые функции
import { fetchAIResponse, fetchSTT } from '@/lib/functions';

const response = await fetchAIResponse({
  provider: selectedProvider,
  userMessage: input,
  // ...
});

// ❌ Не создавайте новые HTTP клиенты
const response = await fetch('/api/chat', { /* ... */ });
```

#### Обработка ошибок:
```typescript
// ✅ Правильная обработка ошибок
try {
  const result = await someAsyncOperation();
  return result;
} catch (error) {
  const errorMessage = error instanceof Error ? error.message : 'Unknown error';
  setError(errorMessage);
  return null;
}
```

### 7. Tauri интеграция

#### Использование существующих команд:
```typescript
// ✅ Используйте готовые Tauri команды
import { invoke } from '@tauri-apps/api/core';

const result = await invoke('get_audio_devices');
const screenshot = await invoke('capture_to_base64');

// ❌ Не создавайте новые команды без необходимости
```

#### Добавление новых команд (только при необходимости):
```rust
// src-tauri/src/lib.rs
#[tauri::command]
fn my_new_command(param: String) -> Result<String, String> {
    // простая реализация
    Ok(format!("Result: {}", param))
}

// Регистрация в invoke_handler
.invoke_handler(tauri::generate_handler![
    // существующие команды...
    my_new_command,
])
```

## Правила добавления UI компонентов

### 1. Использование существующих компонентов

#### Приоритет использования:
1. **Radix UI** - базовые компоненты
2. **Существующие UI компоненты** - из `src/components/ui/`
3. **Создание нового** - только если нет альтернативы

```typescript
// ✅ Используйте существующие компоненты
import { Button, Card, Dialog, Input } from '@/components/ui';

// ❌ Не создавайте дублирующие компоненты
const MyButton = () => <button>Click me</button>;
```

### 2. Создание новых UI компонентов

#### Только если необходимо:
```typescript
// src/components/ui/my-component.tsx
import * as React from "react";
import { cn } from "@/lib/utils";

interface MyComponentProps extends React.HTMLAttributes<HTMLDivElement> {
  variant?: 'default' | 'secondary';
}

const MyComponent = React.forwardRef<HTMLDivElement, MyComponentProps>(
  ({ className, variant = 'default', ...props }, ref) => {
    return (
      <div
        ref={ref}
        className={cn(
          "base-styles",
          variant === 'secondary' && "secondary-styles",
          className
        )}
        {...props}
      />
    );
  }
);

MyComponent.displayName = "MyComponent";

export { MyComponent };
```

#### Обновление index.ts:
```typescript
// src/components/ui/index.ts
export * from "./my-component";
```

### 3. Создание функциональных компонентов

#### Структура компонента:
```typescript
// src/components/feature/MyFeature.tsx
import React, { useState, useCallback } from 'react';
import { useApp } from '@/contexts';
import { Button, Card } from '@/components/ui';

interface MyFeatureProps {
  onComplete?: (result: any) => void;
}

export const MyFeature: React.FC<MyFeatureProps> = ({ onComplete }) => {
  const { systemPrompt } = useApp();
  const [isActive, setIsActive] = useState(false);

  const handleAction = useCallback(async () => {
    // простая логика
    setIsActive(true);
    try {
      // действие
      onComplete?.(result);
    } finally {
      setIsActive(false);
    }
  }, [onComplete]);

  return (
    <Card className="p-4">
      <Button onClick={handleAction} disabled={isActive}>
        {isActive ? 'Processing...' : 'Action'}
      </Button>
    </Card>
  );
};
```

### 4. Интеграция с существующими модулями

#### Добавление в настройки:
```typescript
// src/components/settings/MySettings.tsx
import { useSettings } from '@/hooks';

export const MySettings = () => {
  const settings = useSettings();
  
  return (
    <div className="space-y-3">
      <h3 className="text-sm font-medium">My Settings</h3>
      {/* настройки */}
    </div>
  );
};

// Добавить в src/components/settings/index.tsx
import { MySettings } from './MySettings';

// В JSX:
<MySettings />
```

## Правила производительности

### 1. React оптимизации

```typescript
// ✅ Используйте useCallback для функций
const handleClick = useCallback(() => {
  // логика
}, [dependencies]);

// ✅ Используйте useMemo для вычислений
const expensiveValue = useMemo(() => {
  return heavyCalculation(data);
}, [data]);

// ✅ Правильные зависимости
useEffect(() => {
  // эффект
}, [dependency1, dependency2]);
```

### 2. Избегайте лишних рендеров

```typescript
// ✅ Мемоизация компонентов
const MemoizedComponent = React.memo(({ data }) => {
  return <div>{data}</div>;
});

// ❌ Не создавайте функции в render
const BadComponent = ({ onClick }) => {
  return (
    <Button onClick={() => onClick('value')}>Click</Button>
  );
};
```

## Правила тестирования

### 1. Проверка функциональности

```typescript
// ✅ Простые тесты без моков
const testFunction = () => {
  const result = myFunction('input');
  expect(result).toBe('expected output');
};

// ❌ Не используйте моки
const mockFunction = jest.fn();
```

### 2. Интеграционные тесты

```typescript
// ✅ Тестируйте реальную интеграцию
const testApiIntegration = async () => {
  const response = await fetchAIResponse({
    provider: testProvider,
    userMessage: 'test message'
  });
  expect(response).toBeDefined();
};
```

## Чек-лист перед коммитом

### ✅ Обязательные проверки:
- [ ] Код следует существующей архитектуре
- [ ] Используются существующие компоненты/хуки
- [ ] Строгая типизация TypeScript
- [ ] Нет дублирования кода
- [ ] Простое решение выбрано
- [ ] Проверены официальные источники
- [ ] Реализован только запрошенный функционал
- [ ] Нет использования моков
- [ ] Обработка ошибок добавлена
- [ ] Производительность оптимизирована

### 🚫 Что НЕ делать:
- [ ] Не переусложнять решения
- [ ] Не изобретать велосипед
- [ ] Не добавлять лишний функционал
- [ ] Не использовать any типы
- [ ] Не создавать дублирующие компоненты
- [ ] Не хардкодить стили
- [ ] Не игнорировать существующие паттерны

## Примеры правильной реализации

### ✅ Простое добавление настройки:
```typescript
// 1. Добавить в типы
interface Settings {
  myNewSetting: boolean;
}

// 2. Добавить в контекст
const [myNewSetting, setMyNewSetting] = useState(false);

// 3. Добавить UI компонент
<Switch 
  checked={myNewSetting} 
  onCheckedChange={setMyNewSetting}
/>
```

### ✅ Простое добавление AI провайдера:
```typescript
// 1. Добавить в константы
export const AI_PROVIDERS = [
  // существующие...
  {
    id: "new-provider",
    curl: `curl https://api.newprovider.com/v1/chat...`,
    responseContentPath: "choices[0].message.content",
    streaming: true,
  },
];
```

### ✅ Простое добавление команды Tauri:
```rust
#[tauri::command]
fn simple_command() -> Result<String, String> {
    Ok("Simple result".to_string())
}
```

## Заключение

Следуйте принципу **KISS (Keep It Simple, Stupid)**:
- Простые решения лучше сложных
- Используйте существующие инструменты
- Не добавляйте лишний функционал
- Всегда проверяйте официальные источники
- Тестируйте с реальными данными

Помните: **лучший код - это код, который не нужно писать**.
