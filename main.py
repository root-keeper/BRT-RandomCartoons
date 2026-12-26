import os
import sys
import random
from rich.console import Console
from rich.progress import Progress, SpinnerColumn, TextColumn, BarColumn, TaskProgressColumn
from config_parser import load_config
from scanner import scan_directory
from history import HistoryManager
from android_adb import ADBManager

console = Console()

def set_working_dir():
    """Устанавливает рабочую директорию на папку с исполняемым файлом."""
    if getattr(sys, 'frozen', False):
        app_path = os.path.dirname(sys.executable)
    else:
        app_path = os.path.dirname(os.path.abspath(__file__))
    os.chdir(app_path)

def main():
    set_working_dir()
    
    # Исправление кодировки для Windows консоли при выводе эмодзи
    if sys.platform == "win32":
        try:
            sys.stdout.reconfigure(encoding='utf-8')
        except Exception:
            pass

    console.print("[bold cyan]Random Cartoons[/bold cyan] 🎬\n")
    
    try:
        # 1. Загрузка конфига
        config = load_config()

        source_dir = config.get("source_dir")
        adb_path = config.get("adb_path")
        host = config["android"]["host"]
        port = config["android"]["port"]
        dest_dir = config["android"]["destination_dir"]
        default_count = config["selection"]["count"]
        
        # Интерактивный запрос
        try:
            user_input = console.input(f"\nСколько мультиков загрузить? [dim](Нажмите Enter, чтобы загрузить {default_count})[/dim]: ").strip()
            if user_input.isdigit() and int(user_input) > 0:
                count_needed = int(user_input)
            else:
                count_needed = default_count
        except Exception:
            count_needed = default_count
            
        console.print(f"\n📁 Источник: [yellow]{source_dir}[/yellow]")
        if host and host.strip():
            console.print(f"📱 Планшет: [yellow]{host}:{port} (Wi-Fi)[/yellow]")
        else:
            console.print(f"📱 Планшет: [yellow]Поиск по USB кабелю...[/yellow]")
        
        # 2. Сканирование
        with console.status("[bold green]Сканирование папки..."):
            all_videos = scan_directory(source_dir)
            
        if not all_videos:
            console.print("[bold red]В исходной папке не найдено видеофайлов![/bold red]")
            return
            
        console.print(f"✅ Найдено видео: [bold green]{len(all_videos)}[/bold green]")

        # 3. Работа с историей
        history_mgr = HistoryManager(config.get("history_file", "history.json"))
        used_count = history_mgr.get_used_count()
        
        # Фильтруем доступные
        available_videos = [v for v in all_videos if not history_mgr.is_used(v["id"])]
        
        console.print(f"📜 Уже использовано в цикле: [bold blue]{used_count}[/bold blue]")
        console.print(f"🆕 Доступно новых: [bold cyan]{len(available_videos)}[/bold cyan]")

        # Если доступных меньше, чем нужно — начинаем новый цикл
        if len(available_videos) < count_needed:
            console.print("\n[bold yellow]Пул мультиков почти исчерпан![/bold yellow]")
            console.print("Сбрасываю историю и начинаю новый цикл.")
            history_mgr.new_cycle()
            available_videos = all_videos
            
        # Выбираем случайные
        selected = random.sample(available_videos, min(count_needed, len(available_videos)))
        total_size = sum(v["size"] for v in selected)
        total_size_mb = total_size / (1024 * 1024)
        
        console.print(f"\n🎯 Выбрано к передаче: [bold magenta]{len(selected)}[/bold magenta] (~{total_size_mb:.0f} MB)\n")

        # 4. ADB Подключение и передача
        adb = ADBManager(adb_path, host, port)
        
        with console.status("[bold green]Подключение к планшету..."):
            if not adb.connect():
                console.print("[bold red]❌ Не удалось подключиться к планшету![/bold red]")
                if host and host.strip():
                    console.print("Проверьте, включен ли он, находится ли в одной Wi-Fi сети и активна ли беспроводная отладка.")
                else:
                    console.print("Проверьте, подключен ли кабель, и разрешена ли отладка на экране планшета (иногда нужно нажать ОК).")
                return
                
        # 5. Проверка места
        with console.status("[bold green]Проверка свободного места..."):
            if not adb.check_space(dest_dir, total_size):
                console.print("[bold red]❌ На планшете недостаточно свободного места![/bold red]")
                return
                
        # 6. Очистка старой папки
        with console.status("[bold green]Очистка старых мультиков на планшете..."):
            try:
                if not adb.clear_directory(dest_dir):
                    console.print("[bold red]❌ Не удалось очистить старые файлы! Возможно, нет прав доступа.[/bold red]")
                    return
            except ValueError as e:
                console.print(f"[bold red]❌ Ошибка безопасности:[/bold red] {e}")
                return

        # 7. Передача файлов с прогресс-баром
        console.print("\n[bold cyan]Копирование файлов:[/bold cyan]")
        
        success_count = 0
        with Progress(
            SpinnerColumn(),
            TextColumn("[progress.description]{task.description}"),
            BarColumn(),
            TaskProgressColumn(),
            console=console
        ) as progress:
            
            for index, video in enumerate(selected, 1):
                filename = video["filename"]
                # Ограничиваем длину имени для красоты в консоли
                display_name = (filename[:30] + '...') if len(filename) > 33 else filename
                task_desc = f"[{index:02d}/{len(selected):02d}] {display_name}"
                
                # Делаем total=None, чтобы был красивый бесконечный спиннер (т.к. проценты мы не парсим из-за зависаний)
                task_id = progress.add_task(task_desc, total=None)
                
                success, error_msg = adb.push_file(video["full_path"], dest_dir)
                
                if success:
                    history_mgr.add_to_history(video["id"])
                    success_count += 1
                    # При успехе ставим прогресс на 100%
                    progress.update(task_id, total=100, completed=100)
                else:
                    progress.update(task_id, description=f"[red]❌ Ошибка: {display_name}[/red]")
                    progress.console.print(f"  [red]Детали ошибки:[/red] {error_msg.strip()}")
                    
        # 8. Финал
        console.print("\n[bold green]✅ Готово![/bold green]")
        console.print(f"Успешно передано: {success_count}/{len(selected)}")
        console.print("Приятного просмотра!")

    except Exception as e:
        console.print(f"\n[bold red]❌ Произошла критическая ошибка:[/bold red] {e}")
        
    finally:
        # Гарантируем, что окно не закроется мгновенно
        try:
            console.print("\nНажмите Enter для выхода...")
            input()
        except Exception:
            pass

if __name__ == "__main__":
    main()
