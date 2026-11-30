# Restaurar un respaldo

La aplicación no restaura respaldos (requerimientos D-02): se hace a mano, copiando un archivo. La pantalla Respaldo muestra estos mismos pasos.

## Dónde está cada cosa

- **Base en uso**: `%APPDATA%\cl.mundoazul.app\mundoazul.sqlite`. Puede tener al lado `mundoazul.sqlite-wal` y `mundoazul.sqlite-shm`.
- **Respaldos**: en la carpeta elegida en la pantalla Respaldo, con nombre `mundoazul-AAAAMMDD-HHMMSS.sqlite` (fecha y hora del respaldo). Cada respaldo es una base completa en un solo archivo. Un archivo terminado en `.tmp` es un respaldo que no terminó: no lo uses.

## Pasos

1. Cierra Mundo Azul. Si el respaldo al cerrar está activo, espera a que termine.
2. En el Explorador de archivos, escribe `%APPDATA%\cl.mundoazul.app` en la barra de direcciones y presiona Enter.
3. Renombra `mundoazul.sqlite` a `mundoazul-anterior.sqlite`, para poder volver atrás. Borra `mundoazul.sqlite-wal` y `mundoazul.sqlite-shm` si existen: pertenecen a la base anterior.
4. Copia el respaldo elegido desde la carpeta de respaldo a `%APPDATA%\cl.mundoazul.app` y renómbralo `mundoazul.sqlite`.
5. Abre Mundo Azul y revisa que estén los últimos registros esperados.

Si la aplicación no abre o faltan datos, ciérrala, borra el `mundoazul.sqlite` copiado y vuelve a renombrar `mundoazul-anterior.sqlite` a `mundoazul.sqlite`.

## En otro computador

Instala Mundo Azul, ábrelo una vez y ciérralo (así se crea la carpeta de datos), y sigue los pasos anteriores. Luego elige de nuevo la carpeta de respaldo en la pantalla Respaldo.
