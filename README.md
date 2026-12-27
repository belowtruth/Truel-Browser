# Truel para Windows

Versión 0.1.0 · x86-64 · Rust 2021

Abrí Truel.exe en Windows 10 u 11 de 64 bits con [Microsoft Edge WebView2 Evergreen](https://developer.microsoft.com/microsoft-edge/webview2/) actualizado. La compilación es independiente del instalador de Edge y necesita el runtime de WebView2. Se recomienda la versión 128 o posterior por los requisitos de la extensión incluida. El ejecutable no está firmado.

## Primer inicio

El perfil se crea en `%LOCALAPPDATA%\Truel`. La página de inicio se genera localmente. El navegador incluye un filtro por dominios y el ZIP sin modificar de uBlock Origin Lite 2026.1223.54. En el primer inicio Truel extrae el ZIP con tar.exe de Windows y solicita a WebView2 que habilite la extensión en el perfil de navegación de Truel. La extracción puede tardar unos segundos. No se cambia la configuración de otros navegadores.

En el botón de extensiones, comprobá que uBlock Origin Lite aparezca habilitado. Si la extracción o el registro fallan, podés volver a instalarlo desde ese mismo panel. Si falta tar.exe, descomprimí assets/ubol.zip en una carpeta permanente y elegí su manifest.json en Cargar extensión local. No instales dos copias a la vez. Es la versión Manifest V3. No ofrece todas las opciones de uBlock Origin clásico.

Para añadir otra extensión, usá el botón de la pieza de rompecabezas y elegí un manifest.json de una carpeta de confianza. El motor carga las extensiones desde esa ruta. Conservá las carpetas mientras se usen. Las extensiones pueden acceder a las páginas según sus permisos. WebView2 no ofrece una réplica de la tienda de Chrome ni de su barra de extensiones. Algunas API, ventanas emergentes y opciones pueden no funcionar. Truel no actualiza las extensiones descomprimidas. Para cambiarlas, quitá la versión anterior y cargá el paquete actualizado desde una carpeta nueva.

## Atajos

| Teclas | Acción |
| --- | --- |
| Ctrl+L o F6 | Seleccionar la dirección |
| Ctrl+T / Ctrl+W | Abrir o cerrar pestaña |
| Ctrl+Mayús+T | Reabrir la última pestaña cerrada de la sesión |
| Ctrl+Tab / Ctrl+Mayús+Tab | Pestaña siguiente o anterior |
| Ctrl+1 a Ctrl+8 / Ctrl+9 | Elegir una pestaña o ir a la última |
| Alt+← / Alt+→ | Atrás o adelante |
| Ctrl+R o F5 | Recargar |
| Ctrl+D / Ctrl+Mayús+B | Guardar favorito o abrir favoritos |
| Ctrl+H / Ctrl+J | Historial o descargas |
| Ctrl+Mayús+Supr | Abrir el panel de privacidad |
| F11 | Pantalla completa |

Arrastrá una pestaña sobre otra para reordenarlas. El botón central del mouse cierra una pestaña. Desde el menú podés cambiar el buscador y el tema. Los cuatro favoritos más recientes aparecen en la página de inicio.

## Datos y límites

Truel no incluye estadísticas de uso propias, telemetría de interacción ni sugerencias remotas al escribir. Desactiva el inicio de sesión integrado del sistema, el autocompletado general y el guardado automático de contraseñas mediante las opciones del motor. Solicita prevención estricta, administra informes de fallos localmente y mantiene las verificaciones de reputación del runtime. Algunos sitios requieren la prevención equilibrada.

WebView2 guarda datos del perfil, como cookies, caché e historial interno. Windows regula los [datos de diagnóstico de WebView2](https://learn.microsoft.com/microsoft-edge/webview2/concepts/data-privacy). También pueden conectarse servicios del motor, sitios, extensiones y el proveedor de búsqueda elegido. Truel no promete anonimato o ausencia de conexiones de Microsoft.

Los favoritos y las preferencias están en archivos locales de texto. La lista propia del historial está desactivada por defecto. Cuando se habilita, guarda hasta 300 direcciones recientes. Reabrir pestañas usa una lista en memoria de hasta 20 elementos. Para limpiar los datos del perfil usá Menú, Privacidad y Borrar datos de navegación. Para eliminar todos los datos de Truel, cerralo y eliminá su directorio de perfil solo si no necesitás conservar los favoritos, extensiones ni sesiones.

Es una primera versión. No registra asociaciones predeterminadas, no sincroniza, no importa tu perfil de Edge y no tiene actualizador del ejecutable. El sistema actualiza WebView2 por separado. Las ventanas emergentes iniciadas por el usuario se abren como pestañas nuevas. Algunas autenticaciones que requieren una ventana vinculada, esquemas de aplicaciones externas o funciones específicas de Chrome pueden fallar. Revisá el origen y las advertencias de certificados antes de ingresar datos sensibles.

## Compilar

Con Rust estable para x86_64-pc-windows-msvc, herramientas de compilación de Visual Studio para C++ y Windows SDK 10 o posterior, desde la carpeta que contiene Cargo.toml ejecutá lo siguiente en PowerShell.

```powershell
cargo test --locked --offline
cargo build --release --locked --offline
```

El resultado queda en target/release/Truel.exe. No hay dependencias externas de Cargo. build.rs usa rc.exe del Windows SDK para integrar el ícono y los datos de versión. El ícono ya está generado. El script assets/icon.ps1 permite volver a exportarlo.

## Organización

- src/main.rs gestiona los eventos, la ventana activa y las pestañas.
- src/win.rs vincula las funciones nativas de Windows.
- src/com.rs define los tipos y las llamadas COM para WebView2. La carga usa el punto de entrada interno de EmbeddedBrowserWebView.dll del runtime instalado. Una actualización de Microsoft puede requerir ajustes.
- src/views.rs separa la interfaz interna del perfil que muestra páginas externas y aplica filtros de red.
- src/model.rs contiene los buscadores, la validación de URL, las preferencias y las pruebas.
- src/extensions.rs instala y administra las extensiones del perfil.
- ui contiene la interfaz de usuario. El HTML, los estilos, el script y el fondo se integran en el ejecutable.
- src/smoke.rs contiene una prueba opcional de escritorio para compilaciones de depuración. Se mantiene fuera del binario de distribución.
- web contiene el código de la página y sus recursos. Para alojarla, poné el ejecutable y el ZIP de fuentes en la misma carpeta que index.html con los nombres Truel.exe y Truel-Fuente.zip. Si recompilás el ejecutable, actualizá el tamaño y el hash en el HTML.

## Créditos y componentes

uBlock Origin Lite pertenece a Raymond Hill y sus colaboradores. Se incluye como extensión independiente en su [distribución oficial de Chromium](https://github.com/uBlockOrigin/uBOL-home/releases/tag/2026.1223.54). La licencia GPLv3 y las instrucciones del paquete se conservan en assets/ubol.zip como LICENSE.txt y README.md. El código de la extensión y sus instrucciones de compilación se encuentran en el [repositorio de la versión](https://github.com/uBlockOrigin/uBOL-home/tree/2026.1223.54) y el [proyecto uBlock](https://github.com/gorhill/uBlock/tree/master/platform/mv3).

SHA-256 de assets/ubol.zip

`23786d6edc047dbb0705bfa23b1abaea564e0569baa8868599f858c35450ebb5`

WebView2 es un componente separado de Microsoft. El motor no se redistribuye dentro de Truel. La implementación del cargador en Rust usa la técnica documentada por el [proyecto webview](https://github.com/webview/webview/tree/master/core/include/webview/detail/platform/windows/webview2).
