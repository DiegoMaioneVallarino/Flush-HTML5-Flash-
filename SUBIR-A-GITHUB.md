# Subir FlashStudio a GitHub

1. Extrae el ZIP y abre la carpeta flashstudio-mvp en VS Code.
2. En GitHub crea un repositorio vacío llamado flashstudio-mvp. No añadas README, licencia ni .gitignore desde GitHub: el ZIP ya incluye README y .gitignore.
3. Abre una terminal dentro de flashstudio-mvp y ejecuta:

```bash
git init
git add .
git commit -m "feat: initial FlashStudio animation editor MVP"
git branch -M main
git remote add origin https://github.com/TU_USUARIO/flashstudio-mvp.git
git push -u origin main
```

Sustituye TU_USUARIO por tu usuario de GitHub. Autentícate cuando Git lo solicite.

## Probarlo

Puedes abrir dist/index.html directamente. Para desarrollo es preferible servir dist con un servidor estático, por ejemplo la extensión Live Server de VS Code o, si tienes Python:

```bash
python -m http.server 8080 --directory dist
```

Después abre http://localhost:8080.

No requiere npm install ni compilación: dist contiene el código fuente HTML, CSS y JavaScript sin minimizar. Se incluyen las pruebas del runtime, que se ejecutan con `node tests/runtime.test.cjs`.

El código no incluye tus escenas guardadas en el navegador. Para llevarte una escena, usa Guardar proyecto en el editor; después vuelve a cargar el archivo .flash con Abrir.
