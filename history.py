import json
from pathlib import Path

class HistoryManager:
    def __init__(self, history_file: str):
        self.history_file = Path(history_file)
        self.history = self._load()

    def _load(self) -> dict:
        if not self.history_file.is_file():
            return {"cycle": 1, "used": []}
        try:
            with open(self.history_file, "r", encoding="utf-8") as f:
                data = json.load(f)
                # Базовая миграция, если файл пуст или старого формата
                if "used" not in data:
                    data = {"cycle": 1, "used": []}
                return data
        except Exception:
            return {"cycle": 1, "used": []}

    def save(self):
        with open(self.history_file, "w", encoding="utf-8") as f:
            json.dump(self.history, f, indent=4, ensure_ascii=False)

    def is_used(self, file_id: str) -> bool:
        """Проверяет, использовался ли файл в текущем цикле."""
        return file_id in self.history.get("used", [])

    def add_to_history(self, file_id: str):
        """Добавляет файл в историю текущего цикла (в памяти и сразу на диск)."""
        if file_id not in self.history["used"]:
            self.history["used"].append(file_id)
            self.save()

    def new_cycle(self):
        """Сбрасывает пул использованных файлов и увеличивает счетчик циклов."""
        self.history["cycle"] = self.history.get("cycle", 0) + 1
        self.history["used"] = []
        self.save()

    def get_used_count(self) -> int:
        return len(self.history.get("used", []))
