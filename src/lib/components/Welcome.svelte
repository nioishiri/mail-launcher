<script lang="ts">
  import type { IconName } from "$lib/icons";
  import Icon from "./Icon.svelte";

  interface Props {
    loginPending: boolean;
    loginError: string | null;
    onLogin: () => void;
  }

  let { loginPending, loginError, onLogin }: Props = $props();

  const features: { icon: IconName; title: string; text: string }[] = [
    {
      icon: "zap",
      title: "Мгновенный запуск",
      text: "Почта открывается сразу — без долгой загрузки и лишних экранов.",
    },
    {
      icon: "search",
      title: "Поиск и вложения",
      text: "Находите письма по всей почте и сохраняйте файлы в «Загрузки».",
    },
    {
      icon: "archive",
      title: "Метки и порядок",
      text: "Архивируйте, отмечайте звёздочкой и раскладывайте письма по меткам.",
    },
    {
      icon: "bell",
      title: "Уведомления",
      text: "Сообщим о новом письме, пока приложение открыто.",
    },
  ];

  let configHint = $derived(
    loginError !== null &&
      /client[\s_-]*id|MAIL_LAUNCHER_GOOGLE_CLIENT_ID/i.test(loginError),
  );
</script>

<main class="welcome-root">
  <div class="welcome-card">
    <section class="hero" aria-label="О приложении">
      <div class="hero-top">
        <span class="hero-logo" aria-hidden="true">
          <Icon name="mail" size={21} strokeWidth={1.9} />
        </span>
        <span class="hero-brand">Mail Launcher</span>
      </div>

      <div class="hero-copy">
        <span class="hero-eyebrow">Gmail-компаньон для Windows</span>
        <h1>Почта, которая не&nbsp;заставляет ждать.</h1>
        <p>
          Лёгкий настольный клиент для Gmail: быстрый запуск, чистый интерфейс
          и всё необходимое для ежедневной переписки.
        </p>
      </div>

      <ul class="hero-features">
        {#each features as feature (feature.title)}
          <li>
            <span class="feature-icon" aria-hidden="true">
              <Icon name={feature.icon} size={17} />
            </span>
            <span class="feature-text">
              <strong>{feature.title}</strong>
              <span>{feature.text}</span>
            </span>
          </li>
        {/each}
      </ul>

      <p class="hero-foot">Windows 10/11 · Gmail API</p>

      <svg class="hero-art" viewBox="0 0 340 240" fill="none" aria-hidden="true">
        <circle cx="280" cy="42" r="124" fill="white" fill-opacity="0.06" />
        <circle
          cx="280"
          cy="42"
          r="76"
          stroke="white"
          stroke-opacity="0.14"
          stroke-width="1.5"
        />
        <g transform="rotate(-8 190 150)">
          <rect
            x="92"
            y="96"
            width="190"
            height="122"
            rx="16"
            fill="white"
            fill-opacity="0.1"
            stroke="white"
            stroke-opacity="0.42"
            stroke-width="2"
          />
          <path
            d="M100 108 L187 167 L274 108"
            stroke="white"
            stroke-opacity="0.5"
            stroke-width="2.5"
            stroke-linecap="round"
            stroke-linejoin="round"
          />
          <circle cx="282" cy="90" r="22" fill="#FBBF24" />
          <path
            d="M273 90 L280 97 L292 83"
            stroke="#1D4ED8"
            stroke-width="3.2"
            stroke-linecap="round"
            stroke-linejoin="round"
          />
        </g>
      </svg>
    </section>

    <section class="login-panel" aria-labelledby="login-heading">
      <div class="mobile-brand">
        <span class="mobile-logo" aria-hidden="true">
          <Icon name="mail" size={18} strokeWidth={1.9} />
        </span>
        <span>Mail Launcher</span>
      </div>

      <span class="secure-pill">
        <Icon name="shield" size={14} />
        Безопасный вход через Google
      </span>

      <h2 id="login-heading">Добро пожаловать</h2>
      <p class="login-lead">
        Подключите аккаунт Google, чтобы читать, искать и отправлять почту прямо
        из Mail Launcher.
      </p>

      <div class="info-list">
        <div class="info-item">
          <span class="info-icon" aria-hidden="true">
            <Icon name="globe" size={18} />
          </span>
          <div>
            <h3>Вход в системном браузере</h3>
            <p>
              Мы откроем браузер по умолчанию: вы выберете аккаунт Google и
              подтвердите доступ. Пароль вводится только на стороне Google и
              приложению не передаётся.
            </p>
          </div>
        </div>

        <div class="info-item">
          <span class="info-icon" aria-hidden="true">
            <Icon name="lock" size={18} />
          </span>
          <div>
            <h3>Доступ <code>gmail.modify</code></h3>
            <p>
              Разрешение позволяет читать, искать и отправлять письма,
              управлять метками, архивировать и удалять их. Доступ к настройкам
              аккаунта и другим сервисам Google не запрашивается.
            </p>
          </div>
        </div>
      </div>

      {#if loginError}
        <div class="login-error" role="alert">
          <Icon name="alert-circle" size={18} />
          <div class="login-error-body">
            <span>{loginError}</span>
            {#if configHint}
              <small>
                Проверьте, что переменная окружения
                <code>MAIL_LAUNCHER_GOOGLE_CLIENT_ID</code> задана, и
                перезапустите приложение.
              </small>
            {/if}
          </div>
        </div>
      {/if}

      <button
        type="button"
        class="login-btn"
        onclick={onLogin}
        disabled={loginPending}
        aria-busy={loginPending}
      >
        {#if loginPending}
          <span class="spinner login-spinner" aria-hidden="true"></span>
          <span>Ожидаем вход в браузере…</span>
        {:else}
          <svg class="google-g" viewBox="0 0 48 48" aria-hidden="true">
            <path
              fill="#EA4335"
              d="M24 9.5c3.54 0 6.71 1.22 9.21 3.6l6.85-6.85C35.9 2.38 30.47 0 24 0 14.62 0 6.51 5.38 2.56 13.22l7.98 6.19C12.43 13.72 17.74 9.5 24 9.5z"
            />
            <path
              fill="#4285F4"
              d="M46.98 24.55c0-1.57-.15-3.09-.38-4.55H24v9.02h12.94c-.58 2.96-2.26 5.48-4.78 7.18l7.73 6c4.51-4.18 7.09-10.36 7.09-17.65z"
            />
            <path
              fill="#FBBC05"
              d="M10.53 28.59c-.48-1.45-.76-2.99-.76-4.59s.27-3.14.76-4.59l-7.98-6.19C.92 16.46 0 20.12 0 24c0 3.88.92 7.54 2.56 10.78l7.97-6.19z"
            />
            <path
              fill="#34A853"
              d="M24 48c6.48 0 11.93-2.13 15.89-5.81l-7.73-6c-2.15 1.45-4.92 2.3-8.16 2.3-6.26 0-11.57-4.22-13.47-9.91l-7.98 6.19C6.51 42.62 14.62 48 24 48z"
            />
          </svg>
          <span>Войти через Google</span>
        {/if}
      </button>

      {#if loginPending}
        <div class="waiting-hint" role="status">
          <span class="waiting-dot" aria-hidden="true"></span>
          <span>
            Завершите вход в открывшемся окне браузера. После подтверждения
            доступа это окно загрузит вашу почту автоматически.
          </span>
        </div>
      {:else}
        <p class="login-foot">
          Откроется браузер по умолчанию · пароль не вводится в приложении
        </p>
      {/if}
    </section>
  </div>
</main>

<style>
  .welcome-root {
    height: 100vh;
    height: 100dvh;
    overflow-y: auto;
    display: grid;
    place-items: center;
    padding: clamp(14px, 3vh, 32px) clamp(14px, 3vw, 32px);
    background:
      radial-gradient(
        1000px 620px at 8% 0%,
        rgba(37, 99, 235, 0.16),
        transparent 62%
      ),
      radial-gradient(
        900px 600px at 95% 100%,
        rgba(79, 70, 229, 0.13),
        transparent 60%
      ),
      var(--bg-app);
  }

  .welcome-card {
    width: 100%;
    max-width: 980px;
    min-height: 580px;
    display: grid;
    grid-template-columns: minmax(0, 1.06fr) minmax(0, 0.94fr);
    border-radius: 26px;
    border: 1px solid var(--border);
    background: var(--surface);
    box-shadow: var(--shadow-xl);
    overflow: hidden;
  }

  /* ---------- Hero ---------- */

  .hero {
    position: relative;
    isolation: isolate;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    padding: 32px 34px 28px;
    color: #ffffff;
    background:
      radial-gradient(
        520px 420px at 95% 0%,
        rgba(255, 255, 255, 0.18),
        transparent 65%
      ),
      linear-gradient(148deg, #1d4ed8 0%, #2563eb 46%, #4f46e5 100%);
  }

  .hero::before {
    content: "";
    position: absolute;
    inset: 0;
    z-index: -1;
    background-image: radial-gradient(
      rgba(255, 255, 255, 0.18) 1px,
      transparent 1px
    );
    background-size: 22px 22px;
    opacity: 0.35;
    mask-image: linear-gradient(to bottom, rgba(0, 0, 0, 0.65), transparent 70%);
  }

  .hero-top {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 40px;
  }

  .hero-logo {
    width: 38px;
    height: 38px;
    display: grid;
    place-items: center;
    border-radius: 11px;
    background: rgba(255, 255, 255, 0.17);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.22);
    backdrop-filter: blur(6px);
  }

  .hero-brand {
    font-family: var(--font-display);
    font-size: 18px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }

  .hero-copy {
    max-width: 390px;
  }

  .hero-eyebrow {
    display: inline-flex;
    align-items: center;
    height: 26px;
    padding: 0 10px;
    margin-bottom: 14px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.13);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.16);
    font-size: 11.5px;
    font-weight: 600;
    letter-spacing: 0.02em;
    color: rgba(255, 255, 255, 0.94);
  }

  .hero h1 {
    margin: 0 0 12px;
    font-family: var(--font-display);
    font-size: clamp(28px, 3vw, 38px);
    line-height: 1.12;
    font-weight: 750;
    letter-spacing: -0.035em;
    text-wrap: balance;
  }

  .hero-copy p {
    margin: 0;
    max-width: 360px;
    font-size: 14px;
    line-height: 1.58;
    color: rgba(255, 255, 255, 0.82);
  }

  .hero-features {
    list-style: none;
    margin: 26px 0 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 13px;
    max-width: 380px;
  }

  .hero-features li {
    display: flex;
    align-items: flex-start;
    gap: 11px;
  }

  .feature-icon {
    width: 30px;
    height: 30px;
    flex-shrink: 0;
    display: grid;
    place-items: center;
    border-radius: 9px;
    background: rgba(255, 255, 255, 0.13);
    color: #ffffff;
  }

  .feature-text {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
  }

  .feature-text strong {
    font-size: 13px;
    font-weight: 650;
    line-height: 1.35;
    color: #ffffff;
  }

  .feature-text span {
    font-size: 12px;
    line-height: 1.42;
    color: rgba(255, 255, 255, 0.72);
  }

  .hero-foot {
    position: relative;
    z-index: 1;
    margin: auto 0 0;
    padding-top: 22px;
    font-size: 11.5px;
    letter-spacing: 0.03em;
    color: rgba(255, 255, 255, 0.62);
  }

  .hero-art {
    position: absolute;
    right: -52px;
    bottom: -46px;
    z-index: -1;
    width: 344px;
    height: auto;
    pointer-events: none;
    opacity: 0.9;
    -webkit-mask-image: linear-gradient(
      100deg,
      transparent 0%,
      rgba(0, 0, 0, 0.25) 30%,
      #000 58%
    );
    mask-image: linear-gradient(
      100deg,
      transparent 0%,
      rgba(0, 0, 0, 0.25) 30%,
      #000 58%
    );
  }

  /* ---------- Login panel ---------- */

  .login-panel {
    display: flex;
    flex-direction: column;
    justify-content: center;
    padding: 30px 34px 26px;
    background: var(--surface);
    min-width: 0;
  }

  .mobile-brand {
    display: none;
    align-items: center;
    gap: 9px;
    margin-bottom: 20px;
    font-family: var(--font-display);
    font-size: 17px;
    font-weight: 700;
    letter-spacing: -0.02em;
    color: var(--text);
  }

  .mobile-logo {
    width: 34px;
    height: 34px;
    display: grid;
    place-items: center;
    border-radius: 10px;
    background: linear-gradient(135deg, #2f6ff0, #1d4ed8);
    color: #ffffff;
  }

  .secure-pill {
    align-self: flex-start;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    padding: 0 10px;
    margin-bottom: 12px;
    border-radius: 999px;
    background: var(--accent-soft);
    color: var(--accent-strong);
    font-size: 11.5px;
    font-weight: 650;
  }

  .login-panel h2 {
    margin: 0 0 6px;
    font-family: var(--font-display);
    font-size: 26px;
    line-height: 1.18;
    font-weight: 750;
    letter-spacing: -0.03em;
    color: var(--text);
  }

  .login-lead {
    margin: 0 0 18px;
    font-size: 13.5px;
    line-height: 1.52;
    color: var(--text-secondary);
  }

  .info-list {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin-bottom: 18px;
  }

  .info-item {
    display: flex;
    align-items: flex-start;
    gap: 11px;
    padding: 11px 12px;
    border-radius: 13px;
    border: 1px solid var(--border);
    background: var(--surface-2);
  }

  .info-icon {
    width: 32px;
    height: 32px;
    flex-shrink: 0;
    display: grid;
    place-items: center;
    border-radius: 10px;
    background: var(--surface);
    box-shadow: var(--shadow-sm);
    color: var(--accent-strong);
  }

  .info-item h3 {
    margin: 1px 0 3px;
    font-size: 12.5px;
    font-weight: 700;
    line-height: 1.35;
    color: var(--text);
  }

  .info-item p {
    margin: 0;
    font-size: 12px;
    line-height: 1.47;
    color: var(--text-secondary);
  }

  code {
    display: inline-block;
    padding: 0 4px;
    border-radius: 4px;
    background: var(--accent-soft);
    color: var(--accent-strong);
    font-family: "Cascadia Code", "Consolas", "SFMono-Regular", monospace;
    font-size: 0.92em;
    font-weight: 600;
  }

  .info-item h3 code {
    font-size: 11.5px;
  }

  .login-error {
    display: flex;
    align-items: flex-start;
    gap: 9px;
    margin-bottom: 12px;
    padding: 10px 12px;
    border-radius: 11px;
    border: 1px solid var(--danger-border);
    background: var(--danger-soft);
    color: var(--danger-text);
    font-size: 12.5px;
    line-height: 1.45;
    overflow-wrap: anywhere;
    animation: error-in 0.18s ease-out;
  }

  .login-error :global(svg) {
    flex-shrink: 0;
    margin-top: 1px;
  }

  .login-error-body {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .login-error small {
    font-size: 11.5px;
    line-height: 1.45;
    color: var(--danger-text);
    opacity: 0.9;
  }

  .login-error code {
    background: rgba(220, 38, 38, 0.1);
    color: inherit;
  }

  .login-btn {
    width: 100%;
    height: 48px;
    flex-shrink: 0;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 11px;
    border-radius: 12px;
    border: 1px solid #d5dce8;
    background: #ffffff;
    color: #1f2937;
    font-size: 14.5px;
    font-weight: 650;
    letter-spacing: -0.005em;
    box-shadow:
      0 1px 2px rgba(16, 24, 40, 0.06),
      0 8px 20px rgba(16, 24, 40, 0.08);
    transition:
      transform 0.15s ease,
      box-shadow 0.15s ease,
      background 0.15s ease,
      border-color 0.15s ease;
  }

  .login-btn:hover:not(:disabled) {
    background: #f9fbff;
    border-color: #bcc8dc;
    box-shadow:
      0 2px 4px rgba(16, 24, 40, 0.07),
      0 12px 26px rgba(16, 24, 40, 0.12);
    transform: translateY(-1px);
  }

  .login-btn:active:not(:disabled) {
    transform: translateY(0);
  }

  .login-btn:disabled {
    background: #f4f6fa;
    border-color: #d9e0ea;
    color: #475569;
    box-shadow: none;
    transform: none;
  }

  .google-g {
    width: 19px;
    height: 19px;
    flex-shrink: 0;
  }

  .login-spinner {
    width: 18px;
    height: 18px;
    color: var(--accent);
  }

  .login-foot {
    margin: 11px 0 0;
    text-align: center;
    font-size: 11.5px;
    line-height: 1.4;
    color: var(--text-tertiary);
  }

  .waiting-hint {
    display: flex;
    align-items: flex-start;
    gap: 9px;
    margin-top: 11px;
    padding: 10px 12px;
    border-radius: 11px;
    background: var(--info-soft);
    border: 1px solid var(--info-border);
    color: var(--info-text);
    font-size: 12px;
    line-height: 1.45;
  }

  .waiting-dot {
    width: 8px;
    height: 8px;
    margin-top: 5px;
    flex-shrink: 0;
    border-radius: 50%;
    background: currentColor;
    animation: pulse-soft 1.3s ease-in-out infinite;
  }

  @keyframes pulse-soft {
    0%,
    100% {
      opacity: 0.35;
      transform: scale(0.86);
    }
    50% {
      opacity: 1;
      transform: scale(1);
    }
  }

  @keyframes error-in {
    from {
      opacity: 0;
      transform: translateY(-3px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  @media (max-height: 720px) and (min-width: 841px) {
    .welcome-card {
      min-height: 540px;
    }

    .hero {
      padding: 26px 30px 22px;
    }

    .hero-top {
      margin-bottom: 24px;
    }

    .hero-features {
      margin-top: 18px;
      gap: 9px;
    }

    .login-panel {
      padding: 22px 30px 20px;
    }

    .login-lead {
      margin-bottom: 12px;
    }

    .info-list {
      gap: 8px;
      margin-bottom: 12px;
    }

    .info-item {
      padding: 9px 10px;
    }
  }

  @media (max-width: 840px) {
    .welcome-card {
      max-width: 540px;
      grid-template-columns: minmax(0, 1fr);
      min-height: 0;
    }

    .hero {
      display: none;
    }

    .login-panel {
      padding: 28px 26px 24px;
    }

    .mobile-brand {
      display: flex;
    }
  }
</style>
