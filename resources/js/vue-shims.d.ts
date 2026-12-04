// Lets non-Vue type checkers (the Vite Plus linter) resolve .vue imports; vue-tsc reads the real components...
declare module '*.vue' {
    import type { DefineComponent } from 'vue';

    const component: DefineComponent;
    export default component;
}
