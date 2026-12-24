# Unificar el portafolio: rediseño + Learn + publicación

Estado: aprobado.

## Intención

Un solo sitio, `jhintux.dev`, con una sola marca, que muestre habilidades y crezca con proyectos nuevos. Hoy el trabajo está repartido entre el rediseño y la rama `learn`, y el sitio devuelve 404.

**Objetivos:** una sola rama con todo, Learn con la marca JHINTUX, y un sitio publicado que no se rompa en silencio.

**Fuera de alcance:** páginas de detalle y contenido de proyectos (siguiente entrega), mover Contentful a Supabase, rediseñar el panel de administración, escribir lecciones.

**Sería un fracaso si:** se pierde trabajo de `learn`, un build fallido se publica como exitoso, o Learn aparece vacío en el menú.

## Decisiones

### Unión
- Se integra `learn` en `unify-portfolio` con un merge. Chocan `assets/tailwind.css` (se regenera), `components/mod.rs`, `portfolio_nav.rs` y `views/home.rs`.
- En los choques gana el estilo del rediseño y el comportamiento de `learn`.

### Marca
- Las páginas públicas de Learn y el texto de los artículos usan los componentes y colores de la marca. Se elimina el modo oscuro en ellas. Esto adelanta la regla de la guía que pedía dejar `.learn-md` intacto.
- El panel `/admin-*` conserva su estilo, como indica la guía.
- Se quitan del sitio "CARD / …" y "HOVER / EMBER": son notas del Figma.
- Contraste: la insignia ember lleva texto ink; los enlaces al pasar el cursor quedan en ink con subrayado ember.
- `/projects` y `/tils` muestran las secciones existentes en vez de una página vacía.
- "learn" sale en el menú solo si hay al menos un artículo publicado.
- La guía se actualiza con estos cambios y se enlaza desde `AGENTS.md`.

### Prerender
- Las páginas de Learn cargan sus datos con `use_server_future`, para que el título, la descripción y el texto estén en el HTML. Con `use_resource`, como está hoy, no estarían.
- Proyectos y TILs siguen cargándose en el navegador: agregar uno en Contentful no requiere publicar de nuevo.
- La URL canónica por defecto es `https://www.jhintux.dev`.

### Seguridad de Learn
- Las reglas actuales permiten escribir a cualquier usuario autenticado. Una migración nueva limita la lectura de borradores y la escritura a una lista de administradores.
- El Markdown deja pasar HTML crudo, aunque el comentario del código dice lo contrario. Se convierte en texto, con una prueba.

### Publicación
- Un script de build para Vercel instala Rust, el target wasm y una versión fija de `dx`, compila, y termina con error si algo falla o falta `index.html`. Se quita el `|| true`.
- El binario oficial de `dx` para Linux pide glibc 2.39 y la imagen de Vercel trae 2.34: se compila en el primer build y se guarda en `.vercel/cache`.
- El script prerenderiza por su cuenta: en `dx` 0.7.5, `dx bundle --ssg` no lo hace y `dx build --ssg` puede hacerlo antes de tiempo.
- Una dirección que no existe devuelve 404 en vez de la portada. Los TILs, que cargan en el navegador, comparten una página (`/tils/_til`).
- Se conserva el Deploy Hook para republicar cuando se publica una lección.

## Enfoques de publicación

| Enfoque | A favor | En contra |
|---|---|---|
| **A. Compilar en Vercel (elegido)** | Sin tokens nuevos; conserva el Deploy Hook | Hay que instalar Rust en cada build; límite de 45 min |
| B. GitHub Actions + `vercel deploy --prebuilt` | Mejor caché | Requiere un token de Vercel en GitHub y rehacer el webhook |
| C. Compilar en la Mac y subir | Lo más simple | Manual; depende de una sola máquina |

A es la recomendación; se confirma al aprobar este documento. Si el build en Vercel no resulta viable, se pasa a B.

## Verificación
- Pruebas de Markdown; compilación web y servidor.
- `scripts/vercel-build.sh` local: existen `index.html` y las rutas de Learn, con su título en el HTML.
- Revisión en navegador, móvil y escritorio.
- Preview de Vercel revisado antes de pasar a producción.

## Requiere a Eduardo
- Aprobar la instalación del target `wasm32-unknown-unknown`.
- Aprobar subir la rama a GitHub: el repo es público.
- En Supabase: desactivar registros nuevos, y aplicar la migración con su usuario como administrador.
- En Vercel: `SUPABASE_URL`, `SUPABASE_ANON_KEY` y `SITE_URL`.
