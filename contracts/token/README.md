DESX Rewards - contrato piloto
=================================

Descripción
-----------
Contrato sencillo para gestionar recompensas en el token DESX. Funciona como una tesorería: un `admin` inicializado puede enviar tokens desde el contrato hacia usuarios.

Características principales
- `init(admin: Address, token_address: Address)`: inicializa el contrato (solo una vez).
- `reward_user(admin: Address, user: Address, amount: i128)`: transfiere `amount` tokens DESX desde la tesorería del contrato al `user`. Requiere firma del `admin` y saldo suficiente.
- `get_treasury_balance() -> i128`: devuelve el balance del token DESX en la cuenta del contrato.

Buenas prácticas y notas
- Antes de llamar a `reward_user`, el contrato debe tener suficientes tokens DESX (p. ej. hacer una transferencia/mint al address del contrato).
- `init` solo puede ejecutarse una vez; posteriores llamadas producirán panic con el mensaje "Ya inicializado".
- Si el contrato no fue inicializado, llamadas a funciones que dependen de `admin` o `token` producirán panic con mensajes claros.

Cómo construir y probar localmente
---------------------------------
Requisitos:
- `cargo` y `rust` instalados.
- `soroban` (CLI) en PATH para construir el WASM (ej. `stellar contract build`).

Desde la carpeta del contrato:

```bash
cd contracts/hello-world
make build      # requiere `stellar contract` (o reemplazar por el comando correspondiente)
make test       # ejecuta `cargo test`
```

Pruebas y despliegue del piloto
-------------------------------
- Las pruebas unitarias del ejemplo base están limitadas: en entornos de prueba hay que desplegar/registrar un token DESX (o usar utilidades de test de `soroban-sdk`) y transferir tokens a la cuenta del contrato antes de probar `reward_user`.
- Para un piloto en GitHub, incluye:
  - README (este archivo)
  - Makefile (ya existe)
  - Tests: crear tests que 1) inicialicen el contrato, 2) creen/minten un token de prueba, 3) transfieran fondos al contrato, 4) ejecuten `reward_user` y verifiquen balances.

Mejoras sugeridas (siguientes pasos)
- Añadir emisión de eventos al ejecutar `reward_user` para auditoría.
- Reemplazar panics por errores controlados/Result si quieres una API más robusta para integraciones.
- Añadir tests end-to-end que usen utilidades de `soroban-sdk` para crear un token y simular transferencias.

Contacto
--------
Si quieres, puedo:
- Implementar los tests E2E que faltan (necesito permiso para usar utilidades test de `soroban-sdk` y confirmar versiones).
- Añadir eventos y/o migrar a un manejo de errores basado en Result.
