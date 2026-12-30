import tseslint from 'typescript-eslint';
export default tseslint.config({ ignores: ['src/wasm/**', 'dist/**'] }, ...tseslint.configs.strict);
