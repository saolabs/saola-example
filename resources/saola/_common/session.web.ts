/** Bản dist đăng nhập bằng Bearer token và gọi context `api`; trang do server dựng dùng cookie và route của `web`. */
export const isBearer = (): boolean => (window as any).APP_CONFIGS?.auth?.mode === 'bearer';
