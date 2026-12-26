from pathlib import Path
from typing import List, Dict

SUPPORTED_EXTENSIONS = {'.mp4', '.mkv', '.avi', '.mov', '.webm', '.m4v'}

def scan_directory(source_dir: str) -> List[Dict]:
    """
    Сканирует директорию на наличие видеофайлов.
    Возвращает список словарей с метаданными файлов.
    """
    path = Path(source_dir)
    if not path.is_dir():
        raise NotADirectoryError(f"Исходная папка не найдена: {source_dir}")

    video_files = []
    
    # Рекурсивный поиск по всем подпапкам (rglob)
    for file_path in path.rglob('*'):
        if file_path.is_file() and file_path.suffix.lower() in SUPPORTED_EXTENSIONS:
            try:
                stat = file_path.stat()
                
                # Генерируем уникальный ID для истории (относительный путь + размер)
                # Это позволит не путать файлы с одинаковыми именами в разных папках
                rel_path = file_path.relative_to(path).as_posix()
                file_id = f"{rel_path}|{stat.st_size}"
                
                video_files.append({
                    "full_path": str(file_path),
                    "filename": file_path.name,
                    "rel_path": rel_path,
                    "size": stat.st_size,
                    "mtime": stat.st_mtime,
                    "id": file_id
                })
            except Exception as e:
                print(f"Ошибка при чтении метаданных файла {file_path}: {e}")
                
    return video_files
