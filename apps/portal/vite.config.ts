import react from '@vitejs/plugin-react'
import { defineConfig } from 'vitest/config'

export default defineConfig({
	// Relative paths, so DNA's service can serve the built files from any place.
	base: './',
	plugins: [react()],
	test: {
		environment: 'jsdom',
		setupFiles: ['./test/setup.ts'],
		testTimeout: 30_000,
	},
})
