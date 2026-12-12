/** Where the Next.js server reaches the API (also used for the /api proxy below) */
const apiUrl = process.env.API_URL ?? 'http://127.0.0.1:3000'

/** @type {import('next').NextConfig} */
const nextConfig = {
  // Self-contained server for the Docker image
  output: 'standalone',
  // The browser calls the API through this proxy, so only the website needs to be exposed
  rewrites: async () => [
    { source: '/api/:path*', destination: `${apiUrl}/:path*` },
  ],
}

module.exports = nextConfig
