type Env = {
  ASSETS: { fetch(request: Request): Promise<Response> }
  REQUEST_LIMIT: { limit(options: { key: string }): Promise<{ success: boolean }> }
}

export default {
  async fetch(request: Request, env: Env) {
    const url = new URL(request.url)
    const key = request.headers.get('CF-Connecting-IP') || 'local'
    const { success } = await env.REQUEST_LIMIT.limit({ key })
    if (!success) {
      return new Response('Too many requests. Try again in a minute.', {
        status: 429,
        headers: { 'Retry-After': '60', 'Cache-Control': 'no-store' }
      })
    }
    if (!['GET', 'HEAD'].includes(request.method)) {
      return new Response(null, { status: 405, headers: { Allow: 'GET, HEAD' } })
    }
    if (url.hostname === 'www.winisland.dev' || (url.hostname === 'winisland.dev' && url.protocol === 'http:')) {
      return Response.redirect('https://winisland.dev' + url.pathname + url.search, 308)
    }
    const asset = await env.ASSETS.fetch(request)
    const response = new Response(asset.body, asset)
    const headers = response.headers
    headers.set('X-Content-Type-Options', 'nosniff')
    headers.set('Referrer-Policy', 'strict-origin-when-cross-origin')
    headers.set('Permissions-Policy', 'camera=(), microphone=(), geolocation=()')
    headers.set('Content-Security-Policy', "default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'none'")
    if (asset.ok && url.pathname.startsWith('/assets/')) {
      headers.set('Cache-Control', 'public, max-age=31536000, immutable')
    }
    return response
  }
}
