# HustDesk

Ứng dụng Linux Desktop tối giản viết bằng **Rust + Tauri 2**: mở trực tiếp `https://chat.zalo.me` với tên **HustDesk**, logo riêng, profile lưu phiên cố định và allowlist điều hướng HTTPS (không cấp quyền IPC cho web bên ngoài).

> Dự án độc lập, không liên kết hay được tài trợ bởi VNG Corporation / Zalo.

## Chạy trên Ubuntu

```bash
npm install
npm run tauri dev
```

## Đóng gói `.deb` và `.AppImage`

```bash
npm run tauri build
```
