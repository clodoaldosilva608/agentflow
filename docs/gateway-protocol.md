# Protocolo do gateway (Fase 7)

Controle remoto sem abrir portas: o gateway em casa faz conexão de saída
(polling HTTPS) para um **broker substituível e auto-hospedável**. O broker
só transporta comandos assinados — ele não decide, não executa e não tem
chaves dos dispositivos.

## Pareamento

1. O dispositivo remoto gera seu par de chaves Ed25519; a privada nunca sai
   do aparelho.
2. O usuário confirma a chave pública (64 hex) no AGENTFLOW e escolhe os
   escopos: `home_read`, `home_control` e, separadamente, `home_critical`
   (fechadura/alarme/portão — não concedido por padrão).
3. Revogar é imediato e bloqueia comandos seguintes daquele dispositivo.

## Comando assinado

```json
{
  "commands": [
    {
      "id": "uuid",
      "deviceId": "celular",
      "toolId": "home.set_state",
      "parameters": { "entity_id": "light.sala", "on": true },
      "requiredScope": "home_control",
      "nonce": "uuid-único",
      "issuedAt": "2026-12-13T02:00:00Z",
      "expiresAt": "2026-12-13T02:05:00Z",
      "signatureHex": "assinatura Ed25519 da forma canônica"
    }
  ]
}
```

O gateway verifica, nesta ordem: Emergency Lock, pareamento/revogação,
escopo, validade (máx. 5 minutos), nonce anti-replay e assinatura.
Comando válido vira **proposta local** e ainda passa pela política e pela
aprovação do núcleo antes de executar. Comando recusado é auditado.

## Broker

Endpoint esperado: `GET {broker}/commands` retornando o JSON acima.
Qualquer serviço que implemente esse contrato serve — inclusive um
auto-hospedado pelo próprio usuário. Sem broker configurado, o controle
remoto fica desligado e a tela diz isso com clareza.
