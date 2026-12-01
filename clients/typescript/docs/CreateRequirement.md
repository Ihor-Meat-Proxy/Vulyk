
# CreateRequirement


## Properties

Name | Type
------------ | -------------
`acceptance_criteria` | string
`description` | string
`external_id` | string
`external_key` | string
`folder_id` | string
`metadata` | any
`source` | string
`title` | string
`url` | string

## Example

```typescript
import type { CreateRequirement } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "acceptance_criteria": null,
  "description": null,
  "external_id": null,
  "external_key": null,
  "folder_id": null,
  "metadata": null,
  "source": null,
  "title": null,
  "url": null,
} satisfies CreateRequirement

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as CreateRequirement
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


