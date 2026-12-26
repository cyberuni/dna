import type { StorybookConfig } from '@storybook/react-vite'

const config: StorybookConfig = {
	framework: '@storybook/react-vite',
	stories: ['../src/**/*.stories.tsx'],
	addons: ['@storybook/addon-a11y'],
	// Nothing is loaded from or sent to the network.
	core: { disableTelemetry: true, disableWhatsNewNotifications: true },
}

export default config
