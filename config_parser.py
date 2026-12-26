import os
import yaml
from pathlib import Path
from dotenv import load_dotenv

def load_config(config_path: str = "config.yaml") -> dict:
    """
    Загружает конфигурацию из YAML файла.
    Если файл не найден, выбрасывает исключение.
    """
    # Загружаем переменные окружения из .env
    load_dotenv()
    
    path = Path(config_path)
    if not path.is_file():
        raise FileNotFoundError(f"Файл конфигурации не найден: {config_path}")
    
    with open(path, "r", encoding="utf-8") as f:
        config = yaml.safe_load(f)
        
    # Переопределяем значения из .env, если они там заданы
    env_host = os.getenv("ANDROID_HOST")
    env_port = os.getenv("ANDROID_PORT")
    
    if env_host:
        config["android"]["host"] = env_host
    if env_port:
        config["android"]["port"] = int(env_port)
        
    return config

if __name__ == "__main__":
    # Быстрый тест парсера
    try:
        config = load_config()
        print("Конфигурация успешно загружена:")
        print(config)
    except Exception as e:
        print(f"Ошибка загрузки конфигурации: {e}")
