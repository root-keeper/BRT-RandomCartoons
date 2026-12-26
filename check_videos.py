import os
import sys
import subprocess
from pathlib import Path
from rich.console import Console
from rich.progress import Progress

console = Console()

SUPPORTED_EXTENSIONS = {'.mp4', '.mkv', '.avi', '.mov', '.webm', '.m4v'}

def check_video(filepath: Path) -> tuple[bool, str]:
    """
    Быстрая проверка файла через ffprobe.
    Возвращает (is_valid, error_reason)
    """
    try:
        # Пытаемся прочитать заголовки и длительность видео
        cmd = [
            "ffprobe", 
            "-v", "error", 
            "-show_entries", "format=duration", 
            "-of", "default=noprint_wrappers=1:nokey=1", 
            f'"{filepath}"'
        ]
        
        # На Windows используем shell=True, чтобы ffprobe нашелся в PATH
        command_str = " ".join(cmd)
        res = subprocess.run(command_str, capture_output=True, text=True, shell=True)
        
        if res.returncode != 0:
            if "not recognized" in res.stderr.lower() or "не является внутренней" in res.stderr.lower():
                return False, "FFmpeg/ffprobe не установлен в системе или недоступен!"
            return False, res.stderr.strip() or "Неизвестная ошибка ffprobe"
            
        duration = res.stdout.strip()
        if not duration or duration == "N/A":
            return False, "Не удалось определить длительность видео (поврежден заголовок)"
            
        return True, ""
    except Exception as e:
        return False, str(e)

def main():
    if sys.platform == "win32":
        try:
            sys.stdout.reconfigure(encoding='utf-8')
        except Exception:
            pass

    console.print("[bold cyan]Утилита проверки видеофайлов на битые заголовки[/bold cyan] 🎥\n")
    
    # Пытаемся взять путь из конфига или запрашиваем вручную
    source_dir = "c:/Multiki/SourceCartoons"
    try:
        from config_parser import load_config
        config = load_config()
        source_dir = config.get("source_dir", source_dir)
    except Exception:
        pass
        
    source_dir = console.input(f"Введите путь к папке с мультиками [dim](Enter = {source_dir})[/dim]: ").strip() or source_dir
    path = Path(source_dir)
    
    if not path.is_dir():
        console.print("[bold red]❌ Папка не найдена![/bold red]")
        input()
        return

    # Собираем все видео
    videos = []
    for f in path.rglob('*'):
        if f.is_file() and f.suffix.lower() in SUPPORTED_EXTENSIONS:
            videos.append(f)
            
    if not videos:
        console.print("[bold yellow]Видео не найдено.[/bold yellow]")
        input()
        return
        
    console.print(f"Найдено файлов для проверки: [bold green]{len(videos)}[/bold green]\n")
    
    bad_files = []
    
    with Progress(console=console) as progress:
        task = progress.add_task("[yellow]Проверка файлов...", total=len(videos))
        
        for video in videos:
            is_valid, err = check_video(video)
            if not is_valid:
                bad_files.append((video, err))
            progress.advance(task)
            
    console.print("\n[bold cyan]=== Итоги проверки ===[/bold cyan]")
    if not bad_files:
        console.print("[bold green]✅ Все файлы целые! Битых видео не найдено.[/bold green]")
    else:
        console.print(f"[bold red]❌ Найдено битых файлов: {len(bad_files)}[/bold red]\n")
        for bad_file, err in bad_files:
            console.print(f"[red]Файл:[/red] {bad_file}")
            console.print(f"[dim]Причина:[/dim] {err}\n")
            
        console.print("[bold yellow]Рекомендуется удалить эти файлы, так как планшет не сможет их проиграть.[/bold yellow]")
        
    console.print("\nНажмите Enter для выхода...")
    input()

if __name__ == "__main__":
    main()
