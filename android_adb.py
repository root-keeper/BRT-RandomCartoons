import subprocess
from pathlib import Path

class ADBManager:
    def __init__(self, adb_path: str, host: str, port: int):
        self.adb_path = Path(adb_path)
        if not self.adb_path.exists():
            raise FileNotFoundError(f"Исполняемый файл ADB не найден: {adb_path}")
        self.host = host
        self.port = port
        # Если host пустой, считаем что мы работаем по USB
        self.target = f"{host}:{port}" if host and host.strip() else None

    def _run(self, args: list, capture=True) -> subprocess.CompletedProcess:
        cmd = [str(self.adb_path)]
        if self.target:
            cmd.extend(["-s", self.target])
        else:
            cmd.append("-d") # Подключение к USB-устройству
        cmd.extend(args)
        return subprocess.run(cmd, capture_output=capture, text=True, encoding='utf-8')

    def connect(self) -> bool:
        """Подключается к устройству."""
        if not self.target:
            # Для USB просто проверяем, есть ли подключенные устройства
            cmd = [str(self.adb_path), "devices"]
            res = subprocess.run(cmd, capture_output=True, text=True)
            return "\tdevice" in res.stdout
            
        # Сначала просто connect
        cmd = [str(self.adb_path), "connect", self.target]
        res = subprocess.run(cmd, capture_output=True, text=True)
        if "connected to" in res.stdout.lower() or "already connected" in res.stdout.lower():
            return True
        return False

    def check_space(self, path: str, required_bytes: int) -> bool:
        """Проверяет наличие свободного места."""
        res = self._run(["shell", "df", path])
        if res.returncode != 0:
            # Если папки еще нет, df может вернуть ошибку. Проверим корень хранилища.
            fallback = "/sdcard" if path.startswith("/sdcard") else "/"
            res = self._run(["shell", "df", fallback])
            if res.returncode != 0:
                return True # Если df совсем не работает, надеемся на лучшее
        
        # Парсим вывод df
        # Формат обычно: Filesystem 1K-blocks Used Available Use% Mounted on
        lines = res.stdout.strip().split('\n')
        if len(lines) < 2:
            return True # Не смогли распарсить, надеемся на лучшее
        
        parts = lines[1].split()
        if len(parts) >= 4:
            try:
                # Третье или четвертое поле с конца (Available). Обычно 4-й элемент.
                # Будем искать колонку Available по заголовку
                header = lines[0].lower().split()
                try:
                    avail_idx = header.index("available")
                except ValueError:
                    try:
                        avail_idx = header.index("free")
                    except ValueError:
                        avail_idx = 3 # Дефолт
                
                avail_kb = int(parts[avail_idx])
                avail_bytes = avail_kb * 1024
                return avail_bytes > required_bytes
            except ValueError:
                pass
        return True # Fallback

    def clear_directory(self, path: str) -> bool:
        """Очищает папку на устройстве."""
        if not path or path.strip() == "/" or path.strip() == "/sdcard" or path.strip() == "/sdcard/":
            raise ValueError("Попытка удалить системную директорию. Очистка прервана для безопасности.")
        
        if not path.endswith('/'):
            path += '/'
            
        # Удаляем содержимое папки
        res = self._run(["shell", "rm", "-rf", f"{path}*"])
        
        # Гарантируем, что сама папка существует
        self._run(["shell", "mkdir", "-p", path])
        
        return res.returncode == 0

    def push_file(self, local_path: str, remote_dir: str) -> tuple[bool, str]:
        """Передает файл. Возвращает (Успех, Сообщение об ошибке)."""
        cmd = [str(self.adb_path)]
        if self.target:
            cmd.extend(["-s", self.target])
        else:
            cmd.append("-d")
        cmd.extend(["push", local_path, remote_dir])
        
        # Используем run, чтобы не было зависаний на чтении stdout
        process = subprocess.run(
            cmd,
            capture_output=True,
            text=True,
            encoding='utf-8'
        )
        
        if process.returncode == 0:
            return True, ""
        return False, process.stderr
