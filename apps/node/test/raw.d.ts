// Vite's `?raw` suffix imports a file as its text, for source and config guards in tests.
declare module "*?raw" {
  const text: string
  export default text
}
