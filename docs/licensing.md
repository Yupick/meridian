# Licenciamiento de Meridian y sus servicios

> Este documento resume la política del proyecto y no constituye asesoramiento
> legal. La licencia vinculante es el texto de `LICENSE`; los avisos adicionales
> están en `NOTICE`.

## Licencia del código

Meridian se distribuye bajo **GNU Affero General Public License v3.0 o
posterior** (`AGPL-3.0-or-later`).

Esto implica, entre otras obligaciones:

- Conservar copyright, `LICENSE` y `NOTICE`.
- Indicar claramente los cambios realizados.
- Ofrecer a los usuarios el código fuente correspondiente, incluida la versión
  modificada que se use para prestar un servicio en red (cláusula 13).
- No imponer restricciones adicionales sobre las libertades de la AGPL.

La AGPL permite cobrar por el software, por soporte, por servicios gestionados
y por versiones compiladas, siempre que se respeten sus condiciones.

## Servicios del repositorio

Los servicios incluidos en este repositorio (autenticación, archivos, bloque,
volumen cifrado, red, TLS, terminal, GUI y runtimes de guests) forman parte del
mismo trabajo y se distribuyen bajo AGPL-3.0-or-later, salvo que un archivo
indique otra cosa.

Un servicio externo que use Meridian no cambia automáticamente la licencia del
servicio del operador; la AGPL se aplica al software de Meridian y a las obras
derivadas. Para integraciones que no puedan cumplir la AGPL puede acordarse una
licencia comercial separada con el titular del copyright.

## Licencia comercial

El titular del copyright puede ofrecer licencias comerciales, soporte o
excepciones por escrito. La existencia de esa opción no garantiza su
disponibilidad, precio ni condiciones. Cualquier acuerdo comercial prevalece
solo en lo que expresamente indique y no altera la licencia del código público.

## Dependencias de terceros

Meridian usa crates de Rust y herramientas del sistema con sus propias
licencias. Antes de distribuir binarios:

1. Ejecuta `cargo metadata --format-version 1` y revisa las licencias de las
   dependencias del workspace.
2. Conserva los avisos exigidos por cada dependencia.
3. No relicencias código de terceros bajo AGPL si su licencia no lo permite.

Dependencias directas destacadas: `uefi`, `log`, `font8x8` y
`python3-cryptography` (solo QA). Consulta `Cargo.lock` para las versiones
exactas.

## Contribuciones

Las contribuciones se aceptan bajo los términos de la licencia del proyecto
(inbound = outbound), salvo acuerdo escrito distinto. No se exige cesión de
copyright. Al enviar una contribución confirmas que tienes derecho a licenciarla
bajo AGPL-3.0-or-later y que conservas los avisos de terceros.

## Marca y nombre

La AGPL no concede derechos sobre el nombre o los logotipos de Meridian. Las
distribuciones modificadas deben dejar claro que no son la versión oficial y no
pueden sugerir respaldo del proyecto original.

## Garantías y auditoría

El software se ofrece **sin garantía**, según la AGPL. La criptografía se valida
con vectores internos, pero **no ha pasado una auditoría externa**; ver
`docs/crypto-audit.md`. La beta no es apta para datos sensibles.

## Datos de usuarios y servicios

El proyecto no reclama propiedad sobre los datos que el usuario almacene en
Meridian. El operador de un servicio es responsable de:

- la base legal y la privacidad frente a sus usuarios;
- la custodia de claves y copias de seguridad;
- el cumplimiento de la AGPL al ofrecer el servicio en red;
- no usar las claves de desarrollo incluidas en el repositorio.
