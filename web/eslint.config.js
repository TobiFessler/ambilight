import js from "@eslint/js"
import prettierConfig from "eslint-config-prettier/flat"
import importPlugin from "eslint-plugin-import"
import reactPlugin from "eslint-plugin-react"
import reactHooksPlugin from "eslint-plugin-react-hooks"
import reactRefresh from "eslint-plugin-react-refresh"
import globals from "globals"
import { config, configs } from "typescript-eslint"

const eslintConfig = config(
  {
    name: "global-ignores",
    ignores: [
      "dist",
      "node_modules",
      "src/components/ui/*",
      "eslint.config.js",
    ],
  },
  {
    name: `${js.meta.name}/recommended`,
    ...js.configs.recommended,
  },
  configs.strictTypeChecked,
  configs.stylisticTypeChecked,
  {
    name: "eslint-plugin-react/jsx-runtime",
    ...reactPlugin.configs.flat["jsx-runtime"],
  },
  {
    name: "eslint-plugin-react-hooks/recommended",
    plugins: { "react-hooks": reactHooksPlugin },
    rules: { ...reactHooksPlugin.configs.recommended.rules },
  },
  {
    name: "main",
    linterOptions: { reportUnusedDisableDirectives: 2 },
    languageOptions: {
      ecmaVersion: 2022,
      globals: globals.browser,
      parserOptions: {
        projectService: true,
        tsconfigRootDir: import.meta.dirname,
      },
    },
    settings: { react: { version: "detect" } },
    plugins: {
      import: importPlugin,
      "react-refresh": reactRefresh,
    },
    rules: {
      // TypeScript
      "no-undef": "off",
      "@typescript-eslint/no-invalid-void-type": "off",
      "@typescript-eslint/no-unsafe-member-access": "off",
      "@typescript-eslint/no-unsafe-assignment": "off",
      "@typescript-eslint/no-unsafe-call": "off",
      "@typescript-eslint/no-unsafe-return": "off",
      "@typescript-eslint/consistent-type-definitions": ["error", "interface"],
      "@typescript-eslint/consistent-type-imports": [
        "error",
        { prefer: "type-imports", fixStyle: "separate-type-imports" },
      ],
      "@typescript-eslint/no-unused-vars": [
        "warn",
        {
          argsIgnorePattern: "^_",
          varsIgnorePattern: "^_",
          caughtErrorsIgnorePattern: "^_",
        },
      ],
      // Import
      "import/no-relative-parent-imports": "error",
      "import/no-useless-path-segments": ["error", { noUselessIndex: true }],
      "no-restricted-imports": [
        "error",
        {
          paths: [
            {
              name: "react-redux",
              importNames: ["useSelector", "useStore", "useDispatch"],
              message:
                "Please use pre-typed versions from `src/app/hooks.ts` instead.",
            },
          ],
          patterns: [
            {
              group: ["../../*", "../../../*", "../../../../*"],
              message: "Use the `@/` alias instead of deep relative imports.",
            },
          ],
        },
      ],
      // Style
      quotes: ["error", "double", { avoidEscape: true }],
      semi: ["error", "never"],
      "arrow-parens": ["error", "always"],
      "no-console": ["warn", { allow: ["warn", "error"] }],
      "no-debugger": "error",
      "comma-dangle": ["error", "always-multiline"],
      "eol-last": ["error", "always"],
      // React Refresh
      "react-refresh/only-export-components": [
        "warn",
        { allowConstantExport: true },
      ],
    },
  },
  {
    files: ["src/app/hooks.ts"],
    rules: { "no-restricted-imports": "off" },
  },
  {
    name: "disallow-default-exports",
    files: ["src/**/*.{ts,tsx}"],
    plugins: { import: importPlugin },
    rules: { "import/no-default-export": "error" },
  },
  {
    name: "allow-default-exports-in-config",
    files: ["**/*.config.js", "**/*.config.ts"],
    rules: { "import/no-default-export": "off" },
  },
  prettierConfig,
)

export default eslintConfig
