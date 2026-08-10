import { describe, expect, it } from "vitest";

import {
  AIOSON_ACCOUNT_URL,
  SIGNED_OUT,
  SIGN_IN_REDIRECT_SECONDS,
  accountHeadline,
  isConnected,
  planLabel,
  redirectCountdownCopy,
  signInFailure,
} from "./account";
import type { AccountState } from "./models";
import { NativeBridgeError } from "./native-bridge";

function connected(plan = "dev"): AccountState {
  return {
    session: "connected",
    account: { userId: "clx0a1b2c3d4e5f6g7h8", email: "dev@exemplo.com", plan },
  };
}

function failure(code: string, message: string): NativeBridgeError {
  return new NativeBridgeError({ code, message, recoverable: true });
}

describe("estado da sessão AIOSON", () => {
  it("distingue sem sessão, conectada e revogada", () => {
    expect(accountHeadline(SIGNED_OUT).title).toContain("Entrar");
    expect(accountHeadline(SIGNED_OUT).tone).toBe("neutral");

    const revoked = accountHeadline({ session: "revoked", account: null });
    expect(revoked.title).toBe("Sessão encerrada");
    expect(revoked.tone).toBe("warning");
    expect(revoked.copy).toContain("recusou");

    const active = accountHeadline(connected());
    expect(active.title).toBe("Conta conectada");
    expect(active.copy).toContain("dev@exemplo.com");
  });

  /** AC-SUBSCRIBER-GATE-AUTOSTART-SIGNIN-01: email e plano visíveis na janela principal. */
  it("mostra o email e o plano da conta conectada", () => {
    expect(accountHeadline(connected("business")).copy).toBe(
      "dev@exemplo.com · plano BUSINESS",
    );
    expect(planLabel("free")).toBe("Gratuito");
    expect(planLabel("dev")).toBe("DEV");
    expect(planLabel("whatsapp_smart_service")).toBe("WHATSAPP_SMART_SERVICE");
  });

  it("só considera conectada a sessão que traz a conta junto", () => {
    expect(isConnected(connected())).toBe(true);
    expect(isConnected(SIGNED_OUT)).toBe(false);
    expect(isConnected({ session: "connected", account: null })).toBe(false);
    expect(isConnected({ session: "revoked", account: null })).toBe(false);
  });
});

describe("erros de entrada", () => {
  /** AC-SUBSCRIBER-GATE-AUTOSTART-SIGNIN-02: três caminhos distintos e acionáveis. */
  it("separa credencial inválida, conta inativa e servidor indisponível", () => {
    const invalid = signInFailure(failure("invalid_credentials", "Email ou senha inválidos."));
    const inactive = signInFailure(
      failure("account_inactive", "Esta conta não está ativa no aioson.com."),
    );
    const offline = signInFailure(
      failure("service_unavailable", "O aioson.com não respondeu."),
    );

    expect([invalid.code, inactive.code, offline.code]).toEqual([
      "invalid_credentials",
      "account_inactive",
      "service_unavailable",
    ]);
    expect([invalid.action, inactive.action, offline.action]).toEqual([
      "none",
      "open-site",
      "retry",
    ]);
    expect(new Set([invalid.message, inactive.message, offline.message]).size).toBe(3);
  });

  it("não revela se o email existe", () => {
    const message = signInFailure(
      failure("invalid_credentials", "Email ou senha inválidos."),
    ).message.toLowerCase();
    for (const leak of ["não encontrado", "não existe", "cadastr"]) {
      expect(message).not.toContain(leak);
    }
  });

  it("trata rate limit como tentar de novo e falha desconhecida como recuperável", () => {
    expect(signInFailure(failure("rate_limited", "Muitas tentativas.")).action).toBe("retry");
    expect(signInFailure(new Error("boom")).action).toBe("retry");
    expect(signInFailure(new Error("boom")).code).toBe("sign_in_failed");
  });
});

describe("abertura do aioson.com", () => {
  /** O destino é uma página do próprio aioson.com, validada de novo no Rust. */
  it("aponta para o painel do aioson.com em HTTPS", () => {
    expect(AIOSON_ACCOUNT_URL.startsWith("https://aioson.com/")).toBe(true);
  });
});

describe("contagem depois de entrar", () => {
  it("conta de 3 até 1 antes de abrir o app", () => {
    expect(SIGN_IN_REDIRECT_SECONDS).toBe(3);
    expect(redirectCountdownCopy(3)).toContain("3");
    expect(redirectCountdownCopy(2)).toContain("2");
    expect(redirectCountdownCopy(1)).toContain("1");
  });

  it("para de prometer quando a troca já está acontecendo", () => {
    // Em zero a tela está saindo: prometer "em 0…" seria descrever errado.
    expect(redirectCountdownCopy(0)).toBe("Abrindo o app…");
    expect(redirectCountdownCopy(-1)).toBe("Abrindo o app…");
  });

  it("diz que deu certo antes de dizer que vai sair", () => {
    expect(redirectCountdownCopy(3)).toContain("Tudo certo");
  });
});
