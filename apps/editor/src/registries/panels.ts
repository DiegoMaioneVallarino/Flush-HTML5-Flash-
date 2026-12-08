// Visual registry only; no engine or document ownership.
export const panels={
 P01:{id:'properties',label:'Propiedades'},
 P02:{id:'options',label:'Opciones de herramienta',icon:'settings'},
 P03:{id:'outliner',label:'Jerarquía',icon:'layers'},
 P04:{id:'drawing-layers',label:'Superficies de dibujo'},
 P05:{id:'library',label:'Biblioteca'},
 P06:{id:'scenes',label:'Escenas',icon:'scene'},
 P07:{id:'colors',label:'Colores'},
 P08:{id:'brushes',label:'Pinceles'},
 P09:{id:'alignment',label:'Alinear',icon:'align-x-start'},
 P25:{id:'navigator',label:'Navegador',icon:'zoom'},
 P10:{id:'timeline',label:'Línea de tiempo',icon:'film'},
 P11:{id:'sheet',label:'Hoja de exposición',icon:'table'},
 P12:{id:'curves',label:'Curvas',icon:'curve'},
 P24:{id:'history',label:'Historial',icon:'undo'},
 P26:{id:'diagnostics',label:'Diagnóstico',icon:'info'}
} as const;

// Existing dockable views only; P02 stays in its contextual bar.
export const dockPanels = {right:[panels.P01,panels.P05,panels.P06,panels.P03,panels.P09,panels.P25,panels.P07,panels.P08,panels.P04],bottom:[panels.P10,panels.P11,panels.P12,panels.P24,panels.P26]} as const;
